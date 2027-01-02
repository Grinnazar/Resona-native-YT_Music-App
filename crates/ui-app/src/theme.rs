use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, IconData, Margin, Painter,
    Rect, Shape, Stroke, Style, TextStyle, Vec2, Visuals,
};
use serde::{Deserialize, Serialize};

// ============================================================================
// Inks that do not depend on the room
// ============================================================================

/// Resona's own coral.
pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0x3B, 0x5C);

/// Cream paper white for titles and anything that has to be read first.
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xFF, 0xF8, 0xEC);
/// Cream at 76 %: see-through, so it takes on the colour of the wall it is printed on.
pub const TEXT_SECONDARY: Color32 = Color32::from_rgba_premultiplied(194, 188, 179, 194);
/// Cream at 59 %. Still 4.5:1 on every wall.
pub const TEXT_MUTED: Color32 = Color32::from_rgba_premultiplied(150, 146, 139, 150);

/// Warm black for print on bright stickers and keys.
pub const INK_DARK: Color32 = Color32::from_rgb(0x1C, 0x14, 0x10);

pub const WARNING: Color32 = Color32::from_rgb(0xFF, 0xC2, 0x4A);
pub const DANGER: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x80);

// ============================================================================
// Layout Metrics
// ============================================================================

pub const SIDEBAR_WIDTH: f32 = 236.0;
/// Height of the counter at the bottom with the standard progress bar.
pub const PLAYER_BAR_HEIGHT: f32 = 92.0;
/// Extra height while a custom progress bar is switched on: its picture stays on the counter and
/// covers nothing of the page.
pub const PLAYER_BAR_ADAPTIVE_EXTRA: f32 = crate::progress_bar::BAR_UP + 12.0;

// ============================================================================
// Color Math (RGB <-> HSL, Blending, WCAG Relative Luminance)
// ============================================================================

/// Linearly blends two colors by `t` in `[0.0, 1.0]`.
#[inline]
pub fn blend_rgb(a: Color32, b: Color32, t: f32) -> Color32 {
    if a.a() != 255 || b.a() != 255 {
        return lerp_rgba(a, b, t);
    }
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round().clamp(0.0, 255.0) as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round().clamp(0.0, 255.0) as u8,
    )
}

/// Linearly interpolates two `Color32` values including alpha (in unmultiplied RGBA space).
#[inline]
pub fn lerp_rgba(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let [ar, ag, ab, aa] = a.to_srgba_unmultiplied();
    let [br, bg, bb, ba] = b.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(
        (ar as f32 * inv + br as f32 * t).round().clamp(0.0, 255.0) as u8,
        (ag as f32 * inv + bg as f32 * t).round().clamp(0.0, 255.0) as u8,
        (ab as f32 * inv + bb as f32 * t).round().clamp(0.0, 255.0) as u8,
        (aa as f32 * inv + ba as f32 * t).round().clamp(0.0, 255.0) as u8,
    )
}

/// Returns `c` with its alpha replaced by `alpha` (`0..=255`, unmultiplied).
#[inline]
pub fn with_alpha(c: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

/// Converts sRGB bytes `(r, g, b)` to HSL `(hue_deg [0, 360), sat [0, 1], light [0, 1])`.
pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;
    let l = (max + min) * 0.5;

    if delta < 1e-6 {
        return (0.0, 0.0, l);
    }

    let s = delta / (1.0 - (2.0 * l - 1.0).abs()).max(1e-6);
    let mut h = if (max - rf).abs() < 1e-6 {
        ((gf - bf) / delta) % 6.0
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / delta + 2.0
    } else {
        (rf - gf) / delta + 4.0
    } * 60.0;

    if h < 0.0 {
        h += 360.0;
    }

    (h % 360.0, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

/// Converts HSL `(hue_deg [0, 360), sat [0, 1], light [0, 1])` to opaque sRGB `Color32`.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color32 {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;

    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color32::from_rgb(
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// WCAG 2.1 relative luminance in `[0.0, 1.0]` for an sRGB color.
pub fn relative_luminance(c: Color32) -> f32 {
    #[inline]
    fn lin(ch: u8) -> f32 {
        let s = ch as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// The shade of a hue that is exactly as bright as asked, measured the way the eye does.
/// Blue and yellow walls end up equally dark, so text reads the same in every room.
pub fn tone(hue: f32, sat: f32, luminance: f32) -> Color32 {
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..12 {
        let mid = (lo + hi) * 0.5;
        if relative_luminance(hsl_to_rgb(hue, sat, mid)) < luminance {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hsl_to_rgb(hue, sat, (lo + hi) * 0.5)
}

/// Returns white or dark ink, whichever reads better on `bg`.
pub fn contrast_foreground(bg: Color32) -> Color32 {
    // White holds at least 3.2:1 up to here (coral, indigo, violet); brighter inks get dark print.
    if relative_luminance(bg) > 0.28 {
        INK_DARK
    } else {
        Color32::WHITE
    }
}

// ============================================================================
// The room: every colour on screen, mixed from the record that is playing
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlbumPalette {
    /// The colour of the record: progress, switches, whatever is selected.
    pub primary: Color32,
    pub primary_hover: Color32,
    /// Quiet patch in the colour of the record.
    pub primary_soft: Color32,
    /// Second colour found on the cover.
    pub secondary: Color32,
    /// The wall behind every page.
    pub bg_canvas: Color32,
    /// Sidebar and sheets on the wall.
    pub bg_sidebar: Color32,
    /// The counter at the bottom, menus, drawers and dialogs.
    pub bg_surface: Color32,
    /// Rows and items under the pointer.
    pub bg_hover: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    /// Print on `primary`.
    pub on_primary: Color32,
    /// Keys that start playback.
    pub pop: Color32,
    /// All other keys.
    pub key: Color32,
    pub key_hover: Color32,
    /// Trays that hold text fields and sliders.
    pub tray: Color32,
    /// Halftone on the wall.
    pub dots: Color32,
    /// Poster blocks at the top of a page, and their halftone.
    pub poster: Color32,
    pub poster_dots: Color32,
}

impl Default for AlbumPalette {
    fn default() -> Self {
        Self::default_studio()
    }
}

static HOUSE: LazyLock<AlbumPalette> =
    LazyLock::new(|| AlbumPalette::room(ACCENT, Color32::from_rgb(0xFF, 0xB0, 0x5C), 194.0, 0.58, 0.0));
static GRAPHITE: LazyLock<AlbumPalette> = LazyLock::new(|| {
    AlbumPalette::room(Color32::from_rgb(0xD4, 0xD8, 0xE4), Color32::from_rgb(0x9A, 0xA3, 0xB8), 228.0, 0.07, 0.0)
});

impl AlbumPalette {
    /// The house colours while nothing plays: petrol walls and Resona's coral.
    pub fn default_studio() -> Self {
        *HOUSE
    }

    /// Black covers get a black room.
    pub fn pitch_black() -> Self {
        Self {
            primary: Color32::from_rgb(0xE6, 0xE8, 0xEF),
            secondary: Color32::from_rgb(0x9E, 0xA4, 0xB4),
            bg_canvas: Color32::from_rgb(0x04, 0x04, 0x06),
            bg_sidebar: Color32::from_rgb(0x10, 0x10, 0x13),
            on_primary: INK_DARK,
            ..Self::amoled_pitch_black()
        }
    }

    /// Unlit pixels on OLED screens: a pure black wall with cream print.
    pub const fn amoled_pitch_black() -> Self {
        Self {
            primary: Color32::from_rgb(0xF6, 0xF1, 0xE8),
            primary_hover: Color32::WHITE,
            primary_soft: Color32::from_rgb(0x2B, 0x2B, 0x31),
            secondary: Color32::from_rgb(0xB4, 0xB0, 0xAA),
            bg_canvas: Color32::BLACK,
            bg_sidebar: Color32::from_rgb(0x08, 0x08, 0x0A),
            bg_surface: Color32::from_rgb(0x16, 0x16, 0x1A),
            bg_hover: Color32::from_rgb(0x24, 0x24, 0x2A),
            border_subtle: Color32::from_rgb(0x26, 0x26, 0x2C),
            border_strong: Color32::from_rgb(0x44, 0x44, 0x4D),
            on_primary: INK_DARK,
            pop: Color32::from_rgb(0xF6, 0xF1, 0xE8),
            key: Color32::from_rgb(0x2C, 0x2C, 0x33),
            key_hover: Color32::from_rgb(0x3A, 0x3A, 0x43),
            tray: Color32::from_rgb(0x1C, 0x1C, 0x21),
            dots: Color32::from_rgb(0x14, 0x14, 0x17),
            poster: Color32::from_rgb(0x1C, 0x1C, 0x21),
            poster_dots: Color32::from_rgb(0x2C, 0x2C, 0x33),
        }
    }

    /// White, silver and grey covers.
    pub fn graphite_platinum() -> Self {
        *GRAPHITE
    }

    #[cfg(test)]
    pub fn from_primary(primary: Color32, secondary: Color32) -> Self {
        Self::from_primary_with_mood(primary, secondary, 0.0)
    }

    /// Paints the room in the colour of the record. `darkness` (`0.0..=1.0`) turns the light down
    /// for moody covers.
    pub fn from_primary_with_mood(primary: Color32, secondary: Color32, darkness: f32) -> Self {
        let (hue, sat, _) = rgb_to_hsl(primary.r(), primary.g(), primary.b());
        Self::room(primary, secondary, hue, (sat * 0.72).clamp(0.10, 0.60), darkness)
    }

    /// Mixes all surfaces from one hue. Every step has a fixed brightness, so contrast is the same
    /// for a blue, a yellow and a red room.
    fn room(primary: Color32, secondary: Color32, hue: f32, sat: f32, darkness: f32) -> Self {
        let dim = 1.0 - darkness.clamp(0.0, 1.0) * 0.30;
        let ink = |s: f32, luminance: f32| tone(hue, sat * s, luminance * dim);
        // Dark blues and reds need a little more light to be seen on their own wall.
        let primary = if relative_luminance(primary) < 0.17 {
            let (h, s, _) = rgb_to_hsl(primary.r(), primary.g(), primary.b());
            tone(h, s, 0.17)
        } else {
            primary
        };
        let (ph, ps, _) = rgb_to_hsl(primary.r(), primary.g(), primary.b());
        let primary_hover = tone(ph, ps, (relative_luminance(primary) * 1.3 + 0.05).min(0.85));
        let grey = sat < 0.09;
        Self {
            primary,
            primary_hover,
            primary_soft: ink(1.0, 0.072),
            secondary,
            bg_canvas: ink(1.0, 0.0125),
            bg_sidebar: ink(0.96, 0.0235),
            bg_surface: ink(0.92, 0.036),
            bg_hover: ink(0.85, 0.058),
            border_subtle: ink(0.80, 0.052),
            border_strong: ink(0.70, 0.115),
            on_primary: contrast_foreground(primary),
            pop: if grey { Color32::from_rgb(0xF6, 0xF1, 0xE8) } else { crate::kit::ink::BUTTER },
            key: ink(0.72, 0.078),
            key_hover: ink(0.68, 0.112),
            tray: ink(1.0, 0.0065),
            dots: ink(1.0, 0.0255),
            poster: ink(1.05, 0.066),
            poster_dots: ink(1.05, 0.112),
        }
    }

    /// Smoothly interpolates between two rooms by `t` in `[0.0, 1.0]`.
    pub fn lerp(a: Self, b: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |x: Color32, y: Color32| blend_rgb(x, y, t);
        let primary = mix(a.primary, b.primary);
        Self {
            primary,
            primary_hover: mix(a.primary_hover, b.primary_hover),
            primary_soft: mix(a.primary_soft, b.primary_soft),
            secondary: mix(a.secondary, b.secondary),
            bg_canvas: mix(a.bg_canvas, b.bg_canvas),
            bg_sidebar: mix(a.bg_sidebar, b.bg_sidebar),
            bg_surface: mix(a.bg_surface, b.bg_surface),
            bg_hover: mix(a.bg_hover, b.bg_hover),
            border_subtle: mix(a.border_subtle, b.border_subtle),
            border_strong: mix(a.border_strong, b.border_strong),
            on_primary: contrast_foreground(primary),
            pop: mix(a.pop, b.pop),
            key: mix(a.key, b.key),
            key_hover: mix(a.key_hover, b.key_hover),
            tray: mix(a.tray, b.tray),
            dots: mix(a.dots, b.dots),
            poster: mix(a.poster, b.poster),
            poster_dots: mix(a.poster_dots, b.poster_dots),
        }
    }

    /// Convenience helper: `primary` with custom unmultiplied alpha.
    #[inline]
    pub fn secondary_alpha(&self, alpha: u8) -> Color32 {
        with_alpha(self.secondary, alpha)
    }

    #[inline]
    pub fn primary_alpha(&self, alpha: u8) -> Color32 {
        with_alpha(self.primary, alpha)
    }
}

// ============================================================================
// User-Selectable Theme Styles & Persistent Settings (`settings.json`)
// ============================================================================

/// User-selectable color theme style (Auto album-art adaptation or locked studio preset).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeStyle {
    #[default]
    AutoAlbum,
    PitchBlack,
    Monochrome,
    ObsidianCrimson,
    MidnightBlue,
    EmeraldNight,
    WarmAmber,
    VioletSynth,
    RoseQuartz,
    TealWave,
}

impl ThemeStyle {
    pub const ALL: &'static [Self] = &[
        Self::AutoAlbum,
        Self::PitchBlack,
        Self::Monochrome,
        Self::ObsidianCrimson,
        Self::MidnightBlue,
        Self::EmeraldNight,
        Self::WarmAmber,
        Self::VioletSynth,
        Self::RoseQuartz,
        Self::TealWave,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::AutoAlbum => "Match the cover",
            Self::PitchBlack => "Blackout",
            Self::Monochrome => "Graphite",
            Self::ObsidianCrimson => "Cherry",
            Self::MidnightBlue => "Blueberry",
            Self::EmeraldNight => "Mint",
            Self::WarmAmber => "Honey",
            Self::VioletSynth => "Grape",
            Self::RoseQuartz => "Bubblegum",
            Self::TealWave => "Lagoon",
        }
    }

    /// Returns `Some(palette)` for locked presets, or `None` for `AutoAlbum`.
    pub fn preset_palette(self) -> Option<AlbumPalette> {
        static ROOMS: LazyLock<Vec<Option<AlbumPalette>>> =
            LazyLock::new(|| ThemeStyle::ALL.iter().map(|s| s.mix_palette()).collect());
        ROOMS[Self::ALL.iter().position(|s| *s == self)?]
    }

    fn mix_palette(self) -> Option<AlbumPalette> {
        let room = |primary: u32, secondary: u32, darkness: f32| {
            let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
            Some(AlbumPalette::from_primary_with_mood(rgb(primary), rgb(secondary), darkness))
        };
        match self {
            Self::AutoAlbum => None,
            Self::PitchBlack => Some(AlbumPalette::amoled_pitch_black()),
            Self::Monochrome => Some(AlbumPalette::graphite_platinum()),
            Self::ObsidianCrimson => room(0xFF3B5C, 0xFFB05C, 0.0),
            Self::MidnightBlue => room(0x5C8BFF, 0x7B61FF, 0.0),
            Self::EmeraldNight => room(0x1ED796, 0x28B8D8, 0.0),
            Self::WarmAmber => room(0xF5A62E, 0xFF6B4A, 0.0),
            Self::VioletSynth => room(0xA974FF, 0xE052C8, 0.0),
            Self::RoseQuartz => room(0xF75FA6, 0xFF8AB8, 0.0),
            Self::TealWave => room(0x18C4D8, 0x2AE6B2, 0.0),
        }
    }
}

const fn default_true() -> bool {
    true
}

fn default_volume() -> f32 {
    0.85
}

/// Minimum supported user UI scale factor (`85%`).
pub const UI_SCALE_MIN: f32 = 0.85;
/// Maximum supported user UI scale factor (`150%`).
pub const UI_SCALE_MAX: f32 = 1.50;
/// Default UI scale factor (`100%`).
pub const UI_SCALE_DEFAULT: f32 = 1.0;
/// Discrete UI scale presets offered in Settings and keyboard zoom steps.
pub const UI_SCALE_PRESETS: &[f32] = &[0.90, 1.00, 1.15, 1.25, 1.40, 1.50];

/// Default maximum tracks loaded by "Fetch All" in Liked Songs.
pub const LIKED_FETCH_LIMIT_DEFAULT: usize = LIKED_FETCH_LIMIT_PRESETS[0];
/// Preset limits offered in Advanced Settings for "Fetch All" Liked Songs.
pub const LIKED_FETCH_LIMIT_PRESETS: &[usize] = &[500, 1000, 2000, 5000];

pub const fn default_liked_fetch_limit() -> usize {
    LIKED_FETCH_LIMIT_DEFAULT
}

pub const fn default_ui_scale() -> f32 {
    UI_SCALE_DEFAULT
}

/// Clamps a UI scale factor into `[0.85, 1.50]`, rejecting NaN/infinite values back to `1.0`.
pub fn clamp_ui_scale(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(UI_SCALE_MIN, UI_SCALE_MAX)
    } else {
        UI_SCALE_DEFAULT
    }
}

/// Steps `current` up (`delta > 0`) or down (`delta < 0`) across `UI_SCALE_PRESETS`.
pub fn step_ui_scale(current: f32, delta: i32) -> f32 {
    let cur = clamp_ui_scale(current);
    if delta > 0 {
        UI_SCALE_PRESETS
            .iter()
            .copied()
            .find(|&p| p > cur + 0.005)
            .unwrap_or_else(|| {
                let max_preset = *UI_SCALE_PRESETS.last().unwrap_or(&UI_SCALE_MAX);
                cur.max(max_preset)
            })
    } else if delta < 0 {
        UI_SCALE_PRESETS
            .iter()
            .rev()
            .copied()
            .find(|&p| p < cur - 0.005)
            .unwrap_or_else(|| {
                let min_preset = *UI_SCALE_PRESETS.first().unwrap_or(&UI_SCALE_MIN);
                cur.min(min_preset)
            })
    } else {
        cur
    }
}

/// Formats a UI scale factor as a clean integer percentage string (e.g. `"125%"`).
pub fn format_ui_scale_percent(scale: f32) -> String {
    format!("{}%", (clamp_ui_scale(scale) * 100.0).round() as u32)
}

/// Intensity level for real-time music-reactive playback animations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ReactiveLevel {
    Subtle,
    #[default]
    Dynamic,
    Vivid,
}

impl ReactiveLevel {
    pub const ALL: &'static [Self] = &[Self::Subtle, Self::Dynamic, Self::Vivid];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Subtle => "Subtle",
            Self::Dynamic => "Dynamic",
            Self::Vivid => "Vivid",
        }
    }

    pub const fn intensity_mult(self) -> f32 {
        match self {
            Self::Subtle => 0.45,
            Self::Dynamic => 0.85,
            Self::Vivid => 1.25,
        }
    }
}

/// Curated ISO-3166-1 alpha-2 country list for the optional Explore region override.
pub const EXPLORE_COUNTRIES: &[(&str, &str)] = &[
    ("AU", "Australia"),
    ("AT", "Austria"),
    ("BE", "Belgium"),
    ("BR", "Brazil"),
    ("CA", "Canada"),
    ("CH", "Switzerland"),
    ("CZ", "Czechia"),
    ("DE", "Germany"),
    ("DK", "Denmark"),
    ("ES", "Spain"),
    ("FI", "Finland"),
    ("FR", "France"),
    ("GB", "United Kingdom"),
    ("HU", "Hungary"),
    ("IE", "Ireland"),
    ("IN", "India"),
    ("IT", "Italy"),
    ("JP", "Japan"),
    ("KR", "South Korea"),
    ("MX", "Mexico"),
    ("NL", "Netherlands"),
    ("NO", "Norway"),
    ("PL", "Poland"),
    ("PT", "Portugal"),
    ("RO", "Romania"),
    ("SE", "Sweden"),
    ("UA", "Ukraine"),
    ("US", "United States"),
];

pub fn explore_country_label(code: Option<&str>) -> String {
    let Some(raw) = code.map(str::trim).filter(|s| !s.is_empty()) else {
        return "Automatic".to_owned();
    };
    let upper = raw.to_ascii_uppercase();
    if let Some((_, name)) = EXPLORE_COUNTRIES.iter().find(|(c, _)| *c == upper) {
        format!("{name} ({upper})")
    } else {
        upper
    }
}

/// Persisted user UI & playback preferences saved in `<config_dir>/settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub theme_style: ThemeStyle,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    /// Everything that moves is off until asked for, see [`Power::Saver`].
    #[serde(default)]
    pub animations_enabled: bool,
    #[serde(default)]
    pub always_high_res_images: bool,
    /// Full view tells a story and the progress bar is a piece of it. An extra, so everything stays
    /// plain until asked for. [`from_before_styles`] knows what this was made of.
    #[serde(default)]
    pub style_enabled: bool,
    #[serde(default)]
    pub style: crate::progress_bar::ProgressBarStyle,
    /// The progress bar wears the style as well, not only the full view.
    #[serde(default = "default_true")]
    pub style_on_bar: bool,
    #[serde(default)]
    pub scene_resolution: SceneResolution,
    #[serde(default)]
    pub scene_fps: SceneFps,
    #[serde(default)]
    pub music_reactive_enabled: bool,
    #[serde(default)]
    pub music_reactive_level: ReactiveLevel,
    #[serde(default)]
    pub output_device: Option<String>,
    #[serde(default)]
    pub explore_country: Option<String>,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default = "default_true")]
    pub autoplay_radio: bool,
    #[serde(default = "default_true")]
    pub remember_volume: bool,
    #[serde(default = "default_volume")]
    pub saved_volume: f32,
    #[serde(default)]
    pub saved_muted: bool,
    #[serde(default)]
    pub audio_quality: ytm_core::AudioQuality,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    /// Full screen starts with only the scene and a slim bar. Whoever asks for all controls keeps them.
    #[serde(default)]
    pub overlay_controls_shown: bool,
    /// The name in the file is newer than the one here, see [`from_before_low_limit`].
    #[serde(default = "default_liked_fetch_limit", rename = "liked_songs_at_most")]
    pub liked_fetch_limit: usize,
    /// Whether the first start has been through [`crate::views::welcome`]. A file without this is from
    /// somebody who has been here before.
    #[serde(default = "default_true")]
    pub welcomed: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_style: ThemeStyle::default(),
            ui_scale: UI_SCALE_DEFAULT,
            close_to_tray: true,
            animations_enabled: false,
            always_high_res_images: false,
            style_enabled: false,
            style: crate::progress_bar::ProgressBarStyle::Auto,
            style_on_bar: true,
            scene_resolution: SceneResolution::Auto,
            scene_fps: SceneFps::Auto,
            music_reactive_enabled: false,
            music_reactive_level: ReactiveLevel::default(),
            output_device: None,
            explore_country: None,
            auto_check_updates: true,
            launch_at_login: false,
            autoplay_radio: true,
            remember_volume: true,
            saved_volume: 0.85,
            saved_muted: false,
            audio_quality: ytm_core::AudioQuality::Auto,
            sidebar_collapsed: false,
            overlay_controls_shown: false,
            liked_fetch_limit: LIKED_FETCH_LIMIT_DEFAULT,
            welcomed: false,
        }
    }
}

impl AppSettings {
    /// Returns a sanitized volume value in `[0.0, 1.0]`, falling back to `0.85` if non-finite.
    pub fn sanitized_volume(&self) -> f32 {
        if self.saved_volume.is_finite() {
            self.saved_volume.clamp(0.0, 1.0)
        } else {
            default_volume()
        }
    }

    /// The chosen style, `None` for the plain look.
    pub fn chosen_style(&self) -> Option<crate::progress_bar::ProgressBarStyle> {
        self.style_enabled.then_some(self.style)
    }

    /// Whether the progress bar may be an animated one.
    pub fn bar_in_style(&self) -> bool {
        self.style_enabled && self.style_on_bar
    }

    /// Returns a sanitized UI scale value in `[0.85, 1.50]`, falling back to `1.0` if non-finite.
    pub fn sanitized_ui_scale(&self) -> f32 {
        clamp_ui_scale(self.ui_scale)
    }
}

/// How many pixels the scenes behind the full-screen cover are painted with. The graphics card enlarges
/// them to the size of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneResolution {
    /// As many as the machine can do in time.
    #[default]
    Auto,
    P540,
    P720,
    P1080,
    P1440,
    /// Every pixel of the window.
    Full,
}

impl SceneResolution {
    pub const ALL: &'static [Self] = &[Self::Auto, Self::P540, Self::P720, Self::P1080, Self::P1440, Self::Full];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::P540 => "540p",
            Self::P720 => "720p",
            Self::P1080 => "1080p",
            Self::P1440 => "1440p",
            Self::Full => "Full",
        }
    }

    /// Size of the picture along one side for a view that is `high` pixels high, `1.0` is sharp.
    /// `None`: the scene decides.
    pub fn share(self, high: f32) -> Option<f32> {
        let lines = match self {
            Self::Auto => return None,
            Self::P540 => 540.0,
            Self::P720 => 720.0,
            Self::P1080 => 1080.0,
            Self::P1440 => 1440.0,
            Self::Full => return Some(1.0),
        };
        Some((lines / high.max(1.0)).min(1.0))
    }
}

/// The most pictures per second of those scenes. They move in steps of a 60th of a second, so there is
/// nothing to gain above that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneFps {
    /// Follows the strength of "Dance with the music".
    #[default]
    Auto,
    F20,
    F30,
    F60,
}

impl SceneFps {
    pub const ALL: &'static [Self] = &[Self::Auto, Self::F20, Self::F30, Self::F60];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::F20 => "20",
            Self::F30 => "30",
            Self::F60 => "60",
        }
    }

    pub const fn limit(self) -> Option<f32> {
        match self {
            Self::Auto => None,
            Self::F20 => Some(20.0),
            Self::F30 => Some(30.0),
            Self::F60 => Some(60.0),
        }
    }
}

/// How much show the app puts on, from a quiet player to the full spectacle. A shortcut for all
/// settings that cost computing power.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    Saver,
    Balanced,
    Beautiful,
}

impl Power {
    pub const ALL: &'static [Self] = &[Self::Saver, Self::Balanced, Self::Beautiful];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Saver => "Saver",
            Self::Balanced => "Balanced",
            Self::Beautiful => "Beautiful",
        }
    }

    pub const fn note(self) -> &'static str {
        match self {
            Self::Saver => "Nothing moves and nothing is loaded that you do not need. For old computers and long train rides.",
            Self::Balanced => "Records turn, covers are sharp and the room dances with the music. Only the styles stay off.",
            Self::Beautiful => "Everything on: full view tells stories, progress bars come alive and the whole room dances.",
        }
    }

    /// The same in a few words.
    pub const fn in_short(self) -> &'static str {
        match self {
            Self::Saver => "Nothing moves, least work",
            Self::Balanced => "Dances, without styles",
            Self::Beautiful => "Everything on",
        }
    }

    /// Animations, style, music-reactive visuals, large covers.
    const fn switches(self) -> [bool; 4] {
        match self {
            Self::Saver => [false; 4],
            Self::Balanced => [true, false, true, true],
            Self::Beautiful => [true; 4],
        }
    }

    const fn read(s: &AppSettings) -> [bool; 4] {
        [s.animations_enabled, s.style_enabled, s.music_reactive_enabled, s.always_high_res_images]
    }

    /// The preset these settings match, or `None` for a mix of one's own.
    pub fn of(s: &AppSettings) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.switches() == Self::read(s))
    }

    /// Where these settings stand between the first preset (0) and the last one (1). A mix of one's own
    /// is never on a mark, and further on the more of it is switched on.
    pub fn place(s: &AppSettings) -> f32 {
        let on = Self::read(s).iter().filter(|on| **on).count();
        Self::of(s).map_or([0.0, 0.2, 0.35, 0.72, 1.0][on], |p| p as usize as f32 * 0.5)
    }

    pub fn apply(self, s: &mut AppSettings) {
        [s.animations_enabled, s.style_enabled, s.music_reactive_enabled, s.always_high_res_images] = self.switches();
    }
}

/// Returns `<config_dir>/settings.json`.
pub fn settings_file_path() -> Option<PathBuf> {
    ytm_api::auth::config_dir()
        .ok()
        .map(|dir| dir.join("settings.json"))
}

/// Loads `AppSettings` from disk, returning defaults if missing or invalid.
pub fn load_settings() -> AppSettings {
    let Some(path) = settings_file_path() else {
        return AppSettings::default();
    };
    load_settings_from_path(&path)
}

/// Loads `AppSettings` from an explicit path, returning defaults on error.
pub fn load_settings_from_path(path: &Path) -> AppSettings {
    let mut settings: AppSettings = match std::fs::read_to_string(path) {
        Ok(content) => read_settings(&content).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    };
    settings.ui_scale = settings.sanitized_ui_scale();
    settings.style = settings.style.known();
    settings
}

fn read_settings(content: &str) -> Option<AppSettings> {
    let mut read: serde_json::Value = serde_json::from_str(content).ok()?;
    if let Some(all) = read.as_object_mut() {
        from_before_styles(all);
        from_before_low_limit(all);
    }
    serde_json::from_value(read).ok()
}

/// Up to version 1.2.2 there were three switches: the animated progress bar, a story (at first a stage)
/// for rock and metal, and stories for everything else. Whoever had one of them on gets the style, and
/// keeps the plain slider if the bar was off.
fn from_before_styles(all: &mut serde_json::Map<String, serde_json::Value>) {
    if all.contains_key("style_enabled") {
        return;
    }
    let on = |name: &str| all.get(name).and_then(serde_json::Value::as_bool).unwrap_or(false);
    let bar = on("custom_progress_bar_enabled");
    if bar || ["metal_story_enabled", "metal_stage_enabled", "story_scenes_enabled"].into_iter().any(on) {
        all.insert("style_enabled".into(), true.into());
        all.insert("style_on_bar".into(), bar.into());
    }
    if let Some(style) = all.get("progress_bar_style").cloned() {
        all.insert("style".into(), style);
    }
}

/// "Load all" used to start at 2000 songs, and that number went into the file without anybody choosing
/// it. Any other number was a choice and stays.
fn from_before_low_limit(all: &mut serde_json::Map<String, serde_json::Value>) {
    const NOBODY_CHOSE: u64 = 2000;
    if all.contains_key("liked_songs_at_most") {
        return;
    }
    if let Some(limit) = all.get("liked_fetch_limit").filter(|n| n.as_u64() != Some(NOBODY_CHOSE)).cloned() {
        all.insert("liked_songs_at_most".into(), limit);
    }
}

/// Saves `AppSettings` atomically to `<config_dir>/settings.json`.
pub fn save_settings(settings: &AppSettings) {
    let Some(path) = settings_file_path() else {
        return;
    };
    if let Err(err) = save_settings_to_path(&path, settings) {
        tracing::warn!(error = %err, "failed to save settings.json");
    }
}

/// Saves `AppSettings` atomically to an explicit path.
pub fn save_settings_to_path(path: &Path, settings: &AppSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json.as_bytes())?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Manages smooth 400ms album-art color morphing with ZERO idle/minimized repaints once settled.
pub struct DynamicTheme {
    pub current: AlbumPalette,
    start: AlbumPalette,
    target: AlbumPalette,
    source_key: Option<String>,
    transition_started: Option<Instant>,
    transition_duration: Duration,
    last_applied: Option<AlbumPalette>,
}

impl Default for DynamicTheme {
    fn default() -> Self {
        let base = AlbumPalette::default_studio();
        Self {
            current: base,
            start: base,
            target: base,
            source_key: None,
            transition_started: None,
            transition_duration: Duration::from_millis(400),
            last_applied: None,
        }
    }
}

impl DynamicTheme {
    /// Updates the desired palette target. Starts a 400ms ease-out morph unless `instant` is true.
    pub fn set_target(&mut self, source_key: Option<&str>, target: AlbumPalette, instant: bool) {
        if self.source_key.as_deref() == source_key && self.target == target {
            return;
        }
        self.source_key = source_key.map(str::to_owned);
        self.target = target;

        if instant || self.current == target {
            self.start = target;
            self.current = target;
            self.transition_started = None;
        } else {
            self.start = self.current;
            self.transition_started = Some(Instant::now());
        }
    }

    /// Advances active color transition and syncs `egui::Visuals` only when the palette changed.
    /// Returns `true` if still transitioning and the window is visible (caller should repaint).
    pub fn tick(&mut self, ctx: &egui::Context, minimized: bool) -> bool {
        if let Some(started) = self.transition_started {
            let elapsed = started.elapsed().as_secs_f32();
            let dur = self.transition_duration.as_secs_f32().max(0.001);
            let raw_t = (elapsed / dur).clamp(0.0, 1.0);
            if raw_t >= 1.0 {
                self.current = self.target;
                self.transition_started = None;
            } else {
                // Smooth cubic ease-out
                let eased = 1.0 - (1.0 - raw_t).powi(3);
                self.current = AlbumPalette::lerp(self.start, self.target, eased);
            }
        }

        if self.last_applied != Some(self.current) {
            apply_palette_visuals(ctx, &self.current);
            self.last_applied = Some(self.current);
        }

        self.transition_started.is_some() && !minimized
    }

    /// True while a palette crossfade is actively running.
    pub fn is_transitioning(&self) -> bool {
        self.transition_started.is_some()
    }
}

// ============================================================================
// Context Styling & Dynamic Visuals Application
// ============================================================================

/// Configure egui visuals, typography, spacing, and Unicode fallback fonts.
pub fn configure_context(ctx: &egui::Context) {
    install_fonts(ctx);
    crate::kit::load_materials(ctx);

    let default_palette = AlbumPalette::default_studio();
    let mut style = Style {
        visuals: studio_visuals(&default_palette),
        text_styles: [
            (TextStyle::Heading, crate::kit::display(24.0)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
        ]
        .into(),
        ..Default::default()
    };

    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 7.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.bar_outer_margin = 2.0;
    style.spacing.scroll.floating = true;
    style.interaction.selectable_labels = false;

    ctx.set_style(style);
    // Disable egui's unpersisted built-in keyboard zoom so Resona's persistent
    // AppSettings.ui_scale stays the single source of truth.
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
}

/// Applies the active `AlbumPalette` to `egui::Context` visuals cleanly.
pub fn apply_palette_visuals(ctx: &egui::Context, p: &AlbumPalette) {
    ctx.set_visuals(studio_visuals(p));
}

pub fn studio_visuals(p: &AlbumPalette) -> Visuals {
    let mut v = Visuals::dark();
    v.override_text_color = Some(TEXT_PRIMARY);
    v.panel_fill = p.bg_canvas;
    v.window_fill = p.bg_surface;
    v.extreme_bg_color = p.tray;
    v.faint_bg_color = p.bg_sidebar;
    v.code_bg_color = p.bg_sidebar;
    v.hyperlink_color = p.primary_hover;
    v.warn_fg_color = WARNING;
    v.error_fg_color = DANGER;

    let shadow = egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(130) };
    v.window_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::NONE;
    v.window_shadow = shadow;
    v.popup_shadow = shadow;
    v.menu_corner_radius = CornerRadius::same(10);

    v.selection.bg_fill = p.primary_soft;
    v.selection.stroke = Stroke::new(1.0_f32, p.primary_hover);
    v.text_cursor.stroke = Stroke::new(2.0_f32, p.pop);

    for (w, fill) in [
        (&mut v.widgets.noninteractive, p.bg_surface),
        (&mut v.widgets.inactive, p.bg_surface),
        (&mut v.widgets.hovered, p.key_hover),
        (&mut v.widgets.active, p.key),
        (&mut v.widgets.open, p.key),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::new(1.2_f32, TEXT_PRIMARY);
        w.corner_radius = CornerRadius::same(7);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_SECONDARY);
    v
}

// ============================================================================
// Gradients for scrims behind text on pictures
// ============================================================================

/// Paints a smooth vertical linear gradient rectangle in 1 draw call (2 triangles).
pub fn paint_vertical_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex {
        pos: rect.left_top(),
        uv: WHITE_UV,
        color: top,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_top(),
        uv: WHITE_UV,
        color: top,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_bottom(),
        uv: WHITE_UV,
        color: bottom,
    });
    mesh.vertices.push(Vertex {
        pos: rect.left_bottom(),
        uv: WHITE_UV,
        color: bottom,
    });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

// ============================================================================
// Fonts: Dela Gothic One and Onest, with system fonts for all other scripts
// ============================================================================

/// Checks whether an SFNT font binary (TTF/OTF/TTC face 0) contains a `CFF2`
/// table, which `ab_glyph` (used by `epaint`) does not support and would panic on.
pub fn sfnt_is_ab_glyph_compatible(bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }

    let face_offset: usize = match &bytes[0..4] {
        // Standard TrueType / OpenType single face
        [0x00, 0x01, 0x00, 0x00] | b"true" | b"OTTO" => 0,
        // TrueType Collection (TTC) -> locate offset of face 0
        b"ttcf" => {
            if bytes.len() < 16 {
                return false;
            }
            let num_fonts = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
            if num_fonts == 0 {
                return false;
            }
            u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize
        }
        _ => return false,
    };

    if face_offset.saturating_add(12) > bytes.len() {
        return false;
    }

    let sfnt_tag = &bytes[face_offset..face_offset + 4];
    if !matches!(sfnt_tag, [0x00, 0x01, 0x00, 0x00] | b"true" | b"OTTO") {
        return false;
    }

    let num_tables =
        u16::from_be_bytes([bytes[face_offset + 4], bytes[face_offset + 5]]) as usize;
    let table_dir_start = face_offset + 12;
    let table_dir_end = table_dir_start.saturating_add(num_tables.saturating_mul(16));
    if table_dir_end > bytes.len() {
        return false;
    }

    let mut has_glyph_outline = false;
    for i in 0..num_tables {
        let entry = table_dir_start + i * 16;
        let tag = &bytes[entry..entry + 4];
        if tag == b"CFF2" {
            return false;
        }
        if tag == b"glyf" || tag == b"CFF " {
            has_glyph_outline = true;
        }
    }

    has_glyph_outline
}

fn candidate_system_fonts() -> Vec<(&'static str, &'static str)> {
    #[cfg(target_os = "windows")]
    {
        vec![
            ("sys_segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
            ("sys_arial", r"C:\Windows\Fonts\arial.ttf"),
            ("sys_malgun", r"C:\Windows\Fonts\malgun.ttf"),
            ("sys_meiryo", r"C:\Windows\Fonts\meiryo.ttc"),
            ("sys_msyh", r"C:\Windows\Fonts\msyh.ttc"),
            ("sys_msgothic", r"C:\Windows\Fonts\msgothic.ttc"),
            ("sys_seguisym", r"C:\Windows\Fonts\seguisym.ttf"),
        ]
    }
    #[cfg(not(target_os = "windows"))]
    {
        vec![
            (
                "sys_adwaita_sans",
                "/usr/share/fonts/adwaita-sans-fonts/AdwaitaSans-Regular.ttf",
            ),
            (
                "sys_noto_sans_vf",
                "/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf",
            ),
            (
                "sys_noto_sans_deb",
                "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            ),
            (
                "sys_noto_sans_arch",
                "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            ),
            (
                "sys_dejavu_deb",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ),
            (
                "sys_dejavu_fed",
                "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
            ),
            (
                "sys_droid_japanese",
                "/usr/share/fonts/google-droid-sans-fonts/DroidSansJapanese.ttf",
            ),
            (
                "sys_droid_fallback_full",
                "/usr/share/fonts/google-droid-sans-fonts/DroidSansFallbackFull.ttf",
            ),
            (
                "sys_noto_cjk_ot",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            ),
            (
                "sys_noto_cjk_arch",
                "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            ),
            (
                "sys_noto_cjk_fed",
                "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            ),
            (
                "sys_noto_cjk_vf",
                "/usr/share/fonts/google-noto-sans-cjk-vf-fonts/NotoSansCJK-VF.ttc",
            ),
            (
                "sys_wqy_microhei",
                "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            ),
            (
                "sys_noto_symbols",
                "/usr/share/fonts/google-noto-vf/NotoSansSymbols[wght].ttf",
            ),
            (
                "sys_noto_arabic",
                "/usr/share/fonts/google-noto-vf/NotoSansArabic[wght].ttf",
            ),
            (
                "sys_noto_devanagari",
                "/usr/share/fonts/google-noto-vf/NotoSansDevanagari[wght].ttf",
            ),
        ]
    }
}

fn install_fonts(ctx: &egui::Context) {
    use crate::kit::{BOLD_FAMILY, DISPLAY_FAMILY};

    let mut fonts = FontDefinitions::default();
    let built_in: [(&str, &'static [u8]); 3] = [
        ("onest_text", include_bytes!("../../../assets/fonts/Onest-Text.ttf")),
        ("onest_bold", include_bytes!("../../../assets/fonts/Onest-Bold.ttf")),
        ("dela_gothic", include_bytes!("../../../assets/fonts/DelaGothicOne.ttf")),
    ];
    for (key, bytes) in built_in {
        fonts.font_data.insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
    }

    let mut fallbacks: Vec<String> = Vec::new();
    for (key, path_str) in candidate_system_fonts() {
        let path = Path::new(path_str);
        let Ok(meta) = std::fs::metadata(path) else {
            continue;
        };
        if !meta.is_file() || meta.len() > 32 * 1024 * 1024 {
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        if !sfnt_is_ab_glyph_compatible(&bytes) {
            tracing::debug!("skipping incompatible SFNT/CFF2 font: {path_str}");
            continue;
        }
        fonts.font_data.insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
        fallbacks.push(key.to_owned());
        tracing::debug!("loaded Unicode fallback font: {path_str}");
    }
    tracing::info!("configured fonts ({} system fonts for other scripts)", fallbacks.len());

    let emoji = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let stack = |own: &[&str]| -> Vec<String> {
        own.iter().map(|k| (*k).to_owned()).chain(fallbacks.iter().cloned()).chain(emoji.iter().cloned()).collect()
    };
    fonts.families.insert(FontFamily::Proportional, stack(&["onest_text"]));
    fonts.families.insert(FontFamily::Name(BOLD_FAMILY.into()), stack(&["onest_bold"]));
    fonts.families.insert(FontFamily::Name(DISPLAY_FAMILY.into()), stack(&["dela_gothic", "onest_bold"]));
    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        mono.extend(fallbacks);
    }
    ctx.set_fonts(fonts);
}

/// Embedded 64×64 Resona PNG brand icon for window chrome and sidebar header.
pub const RESONA_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/resona-64.png");

/// Loads the embedded Resona 64×64 PNG icon for native window chrome (with procedural fallback).
pub fn load_app_icon() -> IconData {
    if let Ok(img) = image::load_from_memory(RESONA_ICON_PNG) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        if width > 0 && height > 0 {
            return IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            };
        }
    }
    generate_app_icon()
}

/// The logo with exactly as many pixels as it gets on this screen, so it is sharp at every size.
/// `place` tells the ones apart that are seen together.
pub fn logo(ctx: &egui::Context, place: &str, side: f32) -> Option<egui::TextureHandle> {
    const LARGE: &[u8] = include_bytes!("../../../assets/icons/resona-512.png");
    let id = egui::Id::new(("logo", place));
    let px = ((side * ctx.pixels_per_point()).round() as u32).clamp(16, 512);
    if let Some((known, texture)) = ctx.data(|d| d.get_temp::<(u32, egui::TextureHandle)>(id)) {
        if known == px {
            return Some(texture);
        }
    }
    let mut picture = image::load_from_memory(LARGE).ok()?.into_rgba8();
    // Its corners are invisible, and their colour must not bleed into the edge.
    for p in picture.pixels_mut() {
        let a = u16::from(p.0[3]);
        for c in &mut p.0[..3] {
            *c = ((u16::from(*c) * a + 127) / 255) as u8;
        }
    }
    let fine = image::imageops::resize(&picture, px, px, image::imageops::FilterType::Lanczos3);
    let pixels = egui::ColorImage::from_rgba_premultiplied([px as usize; 2], fine.as_raw());
    let texture = ctx.load_texture(format!("logo_{place}"), pixels, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, (px, texture.clone())));
    Some(texture)
}

/// Programmatically generates a crisp 32x32 crimson-coral rounded-square app icon
/// with a centered white play triangle as a fallback for native window chrome.
pub fn generate_app_icon() -> IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    let cx = 15.5f32;
    let cy = 15.5f32;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;

            let qx = (fx - cx).abs() - 8.5;
            let qy = (fy - cy).abs() - 8.5;
            let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - 7.0;
            let alpha = (0.5 - dist).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }

            let t = fy / (size as f32 - 1.0);
            let mut r = 255.0 * (1.0 - t) + 217.0 * t;
            let mut g = 77.0 * (1.0 - t) + 38.0 * t;
            let mut b = 109.0 * (1.0 - t) + 73.0 * t;

            let px = fx - 12.2;
            let py = fy - 15.5;
            let in_tri = (0.0..=10.5).contains(&px) && py.abs() <= (10.5 - px) * 0.62;
            if in_tri {
                r = 255.0;
                g = 255.0;
                b = 255.0;
            }

            let idx = (y * size + x) * 4;
            rgba[idx] = r as u8;
            rgba[idx + 1] = g as u8;
            rgba[idx + 2] = b as u8;
            rgba[idx + 3] = (alpha * 255.0) as u8;
        }
    }

    IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_cff2_variable_fonts() {
        let mut fake_cff2 = Vec::new();
        fake_cff2.extend_from_slice(b"OTTO");
        fake_cff2.extend_from_slice(&1u16.to_be_bytes());
        fake_cff2.extend_from_slice(&[0u8; 6]);
        fake_cff2.extend_from_slice(b"CFF2");
        fake_cff2.extend_from_slice(&[0u8; 12]);
        assert!(!sfnt_is_ab_glyph_compatible(&fake_cff2));
    }

    #[test]
    fn accepts_standard_truetype_glyf_font() {
        let mut fake_ttf = Vec::new();
        fake_ttf.extend_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        fake_ttf.extend_from_slice(&1u16.to_be_bytes());
        fake_ttf.extend_from_slice(&[0u8; 6]);
        fake_ttf.extend_from_slice(b"glyf");
        fake_ttf.extend_from_slice(&[0u8; 12]);
        assert!(sfnt_is_ab_glyph_compatible(&fake_ttf));
    }

    #[test]
    fn generates_valid_app_icon_dimensions() {
        let icon = generate_app_icon();
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.rgba.len(), 32 * 32 * 4);

        let embedded = load_app_icon();
        assert_eq!(embedded.width, 64);
        assert_eq!(embedded.height, 64);
        assert_eq!(embedded.rgba.len(), 64 * 64 * 4);

        // As many pixels as the screen shows, and the same texture as long as that does not change.
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let about = logo(&ctx, "about", 104.0).expect("decode embedded resona-512.png");
        assert_eq!(about.size(), [104, 104]);
        assert_eq!(logo(&ctx, "about", 104.0).map(|t| t.id()), Some(about.id()));
        ctx.set_pixels_per_point(2.0);
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        assert_eq!(logo(&ctx, "about", 104.0).expect("still there").size(), [208, 208]);
    }

    #[test]
    fn rgb_hsl_roundtrip_is_accurate() {
        let samples = [
            Color32::from_rgb(0xFF, 0x3B, 0x5C),
            Color32::from_rgb(0x4C, 0x7E, 0xFF),
            Color32::from_rgb(0x1F, 0xD6, 0x9A),
            Color32::from_rgb(0xF2, 0xA9, 0x3B),
            Color32::from_rgb(0xC0, 0x4C, 0xE8),
        ];
        for c in samples {
            let (h, s, l) = rgb_to_hsl(c.r(), c.g(), c.b());
            let back = hsl_to_rgb(h, s, l);
            assert!((c.r() as i16 - back.r() as i16).abs() <= 2);
            assert!((c.g() as i16 - back.g() as i16).abs() <= 2);
            assert!((c.b() as i16 - back.b() as i16).abs() <= 2);
        }
    }

    #[test]
    fn wcag_contrast_picks_dark_ink_on_bright_accents_and_white_on_deep_accents() {
        // Bright amber / emerald -> dark obsidian ink
        assert_eq!(
            contrast_foreground(Color32::from_rgb(0xF5, 0xB8, 0x41)),
            INK_DARK
        );
        assert_eq!(
            contrast_foreground(Color32::from_rgb(0x22, 0xD8, 0x9C)),
            INK_DARK
        );
        // Deep indigo / crimson -> crisp white
        assert_eq!(
            contrast_foreground(Color32::from_rgb(0x4B, 0x6B, 0xFF)),
            Color32::WHITE
        );
        assert_eq!(contrast_foreground(ACCENT), Color32::WHITE);
    }

    #[test]
    fn power_presets_round_trip_and_the_default_has_no_effects() {
        let mut s = AppSettings::default();
        assert_eq!(Power::of(&s), Some(Power::Saver));
        for &p in Power::ALL {
            p.apply(&mut s);
            assert_eq!(Power::of(&s), Some(p));
        }
        assert_eq!(Power::place(&s), 1.0);
        Power::Balanced.apply(&mut s);
        assert!(s.animations_enabled && s.music_reactive_enabled && s.always_high_res_images);
        assert!(!s.style_enabled);
        assert_eq!(Power::place(&s), 0.5);
        Power::Beautiful.apply(&mut s);
        s.always_high_res_images = false;
        assert_eq!(Power::of(&s), None);
        assert!(Power::place(&s) > 0.5 && Power::place(&s) < 1.0);
    }

    #[test]
    fn a_scene_never_gets_more_pixels_than_the_window_has() {
        assert_eq!(SceneResolution::Auto.share(1080.0), None);
        assert_eq!(SceneResolution::P540.share(1080.0), Some(0.5));
        assert_eq!(SceneResolution::P1440.share(1080.0), Some(1.0));
        assert_eq!(SceneResolution::Full.share(2160.0), Some(1.0));
    }

    #[test]
    fn every_room_is_equally_dark_and_keeps_text_readable() {
        let contrast = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        let over = |ink: Color32, wall: Color32| {
            let rest = 1.0 - f32::from(ink.a()) / 255.0;
            let mix = |i: u8, w: u8| (f32::from(i) + f32::from(w) * rest).round() as u8;
            relative_luminance(Color32::from_rgb(mix(ink.r(), wall.r()), mix(ink.g(), wall.g()), mix(ink.b(), wall.b())))
        };
        for hue in (0..360).step_by(15) {
            let cover = hsl_to_rgb(hue as f32, 0.75, 0.58);
            let room = AlbumPalette::from_primary(cover, cover);
            let wall = relative_luminance(room.bg_canvas);
            assert!((wall - 0.0125).abs() < 0.004, "hue {hue}: wall {wall}");
            let (_, sat, _) = rgb_to_hsl(room.bg_canvas.r(), room.bg_canvas.g(), room.bg_canvas.b());
            assert!(sat > 0.35, "hue {hue}: the wall must show the colour of the record, sat {sat}");
            for surface in [room.bg_canvas, room.bg_sidebar, room.bg_surface] {
                let l = relative_luminance(surface);
                assert!(contrast(over(TEXT_PRIMARY, surface), l) >= 7.0, "hue {hue}");
                assert!(contrast(over(TEXT_SECONDARY, surface), l) >= 5.5, "hue {hue}");
                assert!(contrast(over(TEXT_MUTED, surface), l) >= 4.5, "hue {hue}: {}", contrast(over(TEXT_MUTED, surface), l));
            }
            assert!(contrast(relative_luminance(room.primary), relative_luminance(room.bg_surface)) >= 2.4, "hue {hue}");
            assert!(contrast(over(TEXT_PRIMARY, room.key_hover), relative_luminance(room.key_hover)) >= 4.5);
            assert!(contrast(over(TEXT_SECONDARY, room.poster_dots), relative_luminance(room.poster_dots)) >= 3.8, "hue {hue}");
        }
    }

    #[test]
    fn rooms_blend_from_one_record_to_the_next() {
        let cobalt = Color32::from_rgb(0x4B, 0x76, 0xFF);
        let pal = AlbumPalette::from_primary(cobalt, Color32::from_rgb(0x88, 0x62, 0xFF));
        let house = AlbumPalette::default_studio();
        assert_eq!(AlbumPalette::lerp(house, pal, 0.0), house);
        assert_eq!(AlbumPalette::lerp(house, pal, 1.0), pal);
        assert_eq!(house.primary, ACCENT);
        assert_eq!(pal.primary, cobalt);
    }

    #[test]
    fn dynamic_theme_instant_snap_does_not_transition() {
        let mut dt = DynamicTheme::default();
        assert!(!dt.is_transitioning());
        let pal = AlbumPalette::from_primary(
            Color32::from_rgb(0x1F, 0xD6, 0x9A),
            Color32::from_rgb(0x28, 0xB8, 0xE6),
        );
        dt.set_target(Some("demo://emerald"), pal, true);
        assert!(!dt.is_transitioning());
        assert_eq!(dt.current.primary, pal.primary);

        // Animated target starts transition; setting identical target preserves settled state
        let mut dt2 = DynamicTheme::default();
        dt2.set_target(Some("demo://emerald"), pal, false);
        assert!(dt2.is_transitioning());
    }

    #[test]
    fn theme_style_presets_and_settings_roundtrip() {
        assert!(ThemeStyle::AutoAlbum.preset_palette().is_none());
        let amoled = ThemeStyle::PitchBlack
            .preset_palette()
            .expect("pitch black preset");
        assert_eq!(amoled.bg_canvas, Color32::from_rgb(0x00, 0x00, 0x00));
        assert_eq!(amoled.bg_sidebar, Color32::from_rgb(0x08, 0x08, 0x0A));

        let mono = ThemeStyle::Monochrome
            .preset_palette()
            .expect("monochrome preset");
        assert_eq!(mono.primary, Color32::from_rgb(0xD4, 0xD8, 0xE4));

        for &style in ThemeStyle::ALL {
            assert!(!style.display_name().is_empty());
        }

        let tmp = std::env::temp_dir().join("resona_settings_test.json");
        let saved = AppSettings {
            theme_style: ThemeStyle::PitchBlack,
            ui_scale: 1.25,
            close_to_tray: false,
            animations_enabled: false,
            always_high_res_images: true,
            style_enabled: true,
            style: crate::progress_bar::ProgressBarStyle::Fixed(crate::progress_bar::ProgressGenre::MetalHardRock),
            style_on_bar: false,
            scene_resolution: SceneResolution::P720,
            scene_fps: SceneFps::F30,
            music_reactive_enabled: true,
            music_reactive_level: ReactiveLevel::Vivid,
            output_device: Some("sink-headset".to_owned()),
            explore_country: Some("PL".to_owned()),
            auto_check_updates: false,
            launch_at_login: true,
            autoplay_radio: false,
            remember_volume: false,
            saved_volume: 0.42,
            saved_muted: true,
            audio_quality: ytm_core::AudioQuality::Normal,
            sidebar_collapsed: true,
            overlay_controls_shown: true,
            liked_fetch_limit: 1000,
            welcomed: true,
        };
        save_settings_to_path(&tmp, &saved).expect("save settings");
        let loaded = load_settings_from_path(&tmp);
        assert_eq!(loaded, saved);
        let _ = std::fs::remove_file(&tmp);

        // Legacy v0.2.1 settings.json without `close_to_tray`, `animations_enabled`, or `ui_scale`
        // preserves defaults cleanly.
        let legacy: AppSettings =
            serde_json::from_str(r#"{"theme_style":"ObsidianCrimson"}"#).expect("legacy json");
        assert_eq!(legacy.theme_style, ThemeStyle::ObsidianCrimson);
        assert!((legacy.ui_scale - UI_SCALE_DEFAULT).abs() < 1e-6);
        assert!(legacy.close_to_tray);
        assert!(!legacy.animations_enabled);
        assert!((AppSettings::default().ui_scale - UI_SCALE_DEFAULT).abs() < 1e-6);
        assert!(AppSettings::default().close_to_tray);
        assert!(!AppSettings::default().animations_enabled);
    }

    #[test]
    fn the_three_old_switches_become_one_style() {
        use crate::progress_bar::{ProgressBarStyle, ProgressGenre};
        let of = |json: &str| {
            let s = read_settings(json).expect("still readable");
            (s.style_enabled, s.style_on_bar, s.style)
        };
        let neon = ProgressBarStyle::Fixed(ProgressGenre::SynthwaveRetro);
        // Version 1.2.2 with everything on, and with a look picked by hand.
        let all = r#"{"animations_enabled":true,"custom_progress_bar_enabled":true,"progress_bar_style":"Auto","metal_stage_enabled":true,"story_scenes_enabled":true}"#;
        assert_eq!(of(all), (true, true, ProgressBarStyle::Auto));
        assert_eq!(of(r#"{"custom_progress_bar_enabled":true,"progress_bar_style":{"Fixed":"SynthwaveRetro"}}"#), (true, true, neon));
        // Only a story: the slider stays plain.
        assert_eq!(of(r#"{"metal_stage_enabled":true,"custom_progress_bar_enabled":false}"#), (true, false, ProgressBarStyle::Auto));
        assert_eq!(of(r#"{"metal_story_enabled":true}"#), (true, false, ProgressBarStyle::Auto));
        assert_eq!(of(r#"{"story_scenes_enabled":true}"#), (true, false, ProgressBarStyle::Auto));
        // Nothing was on: the bar will follow if a style is ever chosen, and the look is remembered.
        assert_eq!(of(r#"{"custom_progress_bar_enabled":false,"progress_bar_style":{"Fixed":"SynthwaveRetro"}}"#), (false, true, neon));
        assert_eq!(of("{}"), (false, true, ProgressBarStyle::Auto));
        // Saved once by this version, the old names no longer matter.
        assert_eq!(of(r#"{"style_enabled":false,"custom_progress_bar_enabled":true}"#), (false, true, ProgressBarStyle::Auto));
    }

    #[test]
    fn load_all_starts_at_the_lowest_limit_and_keeps_a_choice() {
        let limit = |json: &str| read_settings(json).expect("still readable").liked_fetch_limit;
        assert_eq!(AppSettings::default().liked_fetch_limit, 500);
        assert_eq!(limit("{}"), 500);
        // Version 1.2.2 wrote its default into the file.
        assert_eq!(limit(r#"{"liked_fetch_limit":2000}"#), 500);
        assert_eq!(limit(r#"{"liked_fetch_limit":5000}"#), 5000);
        assert_eq!(limit(r#"{"liked_fetch_limit":1000}"#), 1000);
        // Chosen in this version.
        assert_eq!(limit(r#"{"liked_songs_at_most":2000,"liked_fetch_limit":500}"#), 2000);
    }

    #[test]
    fn only_a_first_start_is_welcomed() {
        assert!(!AppSettings::default().welcomed);
        assert!(read_settings(r#"{"theme_style":"PitchBlack"}"#).expect("readable").welcomed);
    }

    #[test]
    fn v021_settings_json_deserializes_with_expected_defaults() {
        let legacy_json = r#"{ "theme_style": "PitchBlack" }"#;
        let parsed: AppSettings =
            serde_json::from_str(legacy_json).expect("v0.2.1 settings.json must deserialize");
        assert_eq!(parsed.theme_style, ThemeStyle::PitchBlack);
        assert!((parsed.ui_scale - 1.0).abs() < 1e-6);
        assert!(parsed.close_to_tray);
        assert!(!parsed.animations_enabled);
        assert!(!parsed.style_enabled && parsed.style_on_bar);
        assert_eq!(parsed.style, crate::progress_bar::ProgressBarStyle::Auto);
        assert!(!parsed.music_reactive_enabled);
        assert_eq!(parsed.music_reactive_level, ReactiveLevel::Dynamic);
        assert_eq!(parsed.output_device, None);
        assert_eq!(parsed.explore_country, None);
        assert!(parsed.auto_check_updates);
        assert!(!parsed.launch_at_login);
        assert!(parsed.autoplay_radio);
        assert!(parsed.remember_volume);
        assert!((parsed.saved_volume - 0.85).abs() < 1e-6);
        assert!(!parsed.saved_muted);
        assert_eq!(parsed.audio_quality, ytm_core::AudioQuality::Auto);

        let empty_parsed: AppSettings =
            serde_json::from_str("{}").expect("empty object must deserialize to defaults");
        // Whoever has a file, has been here before.
        assert_eq!(empty_parsed, AppSettings { welcomed: true, ..AppSettings::default() });

        let mut bad_vol = AppSettings {
            saved_volume: f32::NAN,
            ..Default::default()
        };
        assert!((bad_vol.sanitized_volume() - 0.85).abs() < 1e-6);
        bad_vol.saved_volume = 1.8;
        assert!((bad_vol.sanitized_volume() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ui_scale_clamping_nan_stepping_and_v030_compat() {
        // v0.3.0 settings.json without `ui_scale` deserializes cleanly with default 1.0
        let v030_json = r#"{
            "theme_style": "MidnightBlue",
            "close_to_tray": true,
            "animations_enabled": false,
            "auto_check_updates": true,
            "launch_at_login": false,
            "autoplay_radio": true,
            "remember_volume": true,
            "saved_volume": 0.72,
            "saved_muted": false,
            "audio_quality": "High"
        }"#;
        let parsed: AppSettings =
            serde_json::from_str(v030_json).expect("v0.3.0 settings.json must deserialize");
        assert_eq!(parsed.theme_style, ThemeStyle::MidnightBlue);
        assert!((parsed.ui_scale - 1.0).abs() < 1e-6);
        assert!((parsed.sanitized_ui_scale() - 1.0).abs() < 1e-6);

        // Out-of-range and non-finite clamping
        assert!((clamp_ui_scale(f32::NAN) - 1.0).abs() < 1e-6);
        assert!((clamp_ui_scale(f32::INFINITY) - 1.0).abs() < 1e-6);
        assert!((clamp_ui_scale(f32::NEG_INFINITY) - 1.0).abs() < 1e-6);
        assert!((clamp_ui_scale(-1.0) - UI_SCALE_MIN).abs() < 1e-6);
        assert!((clamp_ui_scale(0.50) - UI_SCALE_MIN).abs() < 1e-6);
        assert!((clamp_ui_scale(0.85) - 0.85).abs() < 1e-6);
        assert!((clamp_ui_scale(1.0) - 1.0).abs() < 1e-6);
        assert!((clamp_ui_scale(1.25) - 1.25).abs() < 1e-6);
        assert!((clamp_ui_scale(1.50) - 1.50).abs() < 1e-6);
        assert!((clamp_ui_scale(3.00) - UI_SCALE_MAX).abs() < 1e-6);

        // Loading out-of-range JSON from disk clamps ui_scale automatically
        let tmp_high = std::env::temp_dir().join("resona_ui_scale_high_test.json");
        std::fs::write(&tmp_high, r#"{"ui_scale": 4.25}"#).expect("write high scale");
        let loaded_high = load_settings_from_path(&tmp_high);
        assert!((loaded_high.ui_scale - UI_SCALE_MAX).abs() < 1e-6);
        let _ = std::fs::remove_file(&tmp_high);

        let tmp_low = std::env::temp_dir().join("resona_ui_scale_low_test.json");
        std::fs::write(&tmp_low, r#"{"ui_scale": 0.20}"#).expect("write low scale");
        let loaded_low = load_settings_from_path(&tmp_low);
        assert!((loaded_low.ui_scale - UI_SCALE_MIN).abs() < 1e-6);
        let _ = std::fs::remove_file(&tmp_low);

        // Keyboard zoom stepping up across all presets
        let mut s = 0.90;
        let expected_up = [1.00, 1.15, 1.25, 1.40, 1.50, 1.50];
        for exp in expected_up {
            s = step_ui_scale(s, 1);
            assert!((s - exp).abs() < 1e-6, "expected {exp}, got {s}");
        }

        // Keyboard zoom stepping down across all presets
        let expected_down = [1.40, 1.25, 1.15, 1.00, 0.90, 0.90];
        for exp in expected_down {
            s = step_ui_scale(s, -1);
            assert!((s - exp).abs() < 1e-6, "expected {exp}, got {s}");
        }

        // Intermediate / custom / NaN values
        assert!((step_ui_scale(1.20, 1) - 1.25).abs() < 1e-6);
        assert!((step_ui_scale(1.20, -1) - 1.15).abs() < 1e-6);
        assert!((step_ui_scale(0.85, 1) - 0.90).abs() < 1e-6);
        assert!((step_ui_scale(0.85, -1) - 0.85).abs() < 1e-6);
        assert!((step_ui_scale(f32::NAN, 1) - 1.15).abs() < 1e-6);
        assert!((step_ui_scale(1.25, 0) - 1.25).abs() < 1e-6);

        assert_eq!(format_ui_scale_percent(1.0), "100%");
        assert_eq!(format_ui_scale_percent(1.25), "125%");
        assert_eq!(format_ui_scale_percent(f32::NAN), "100%");
    }
}
