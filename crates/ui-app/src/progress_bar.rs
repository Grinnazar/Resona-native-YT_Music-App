use std::f32::consts::{PI, TAU};

use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2,
};
use ytm_core::Track;

use crate::anim::ReactiveFrame;
use crate::theme::{self, AlbumPalette};

/// The 10 living genre-adaptive 2.5D progress bar concepts for Resona.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProgressBarStyle {
    /// 01 · Calm / Ambient — Growing Botanical Vine
    BotanicalVine,
    /// 02 · Classical / Piano — Silent Piano Key Roll
    SilentPiano,
    /// 03 · Metal / Hard Rock — Molten Lava Fissure
    MoltenLava,
    /// 04 · Electronic / EDM — BPM Electric Spark Arc
    ElectricSpark,
    /// 05 · Lo-Fi / Chillhop — Flowing Liquid Water Wave
    LiquidWater,
    /// 06 · Jazz / Soul — Warm Vacuum Tube Filament
    VacuumTube,
    /// 07 · Hip-Hop / Trap — Hydraulic 808 Bass Equalizer
    Hydraulic808,
    /// 08 · Synthwave / Retro — Neon Horizon Laser Grid
    NeonHorizon,
    /// 09 · Acoustic / Folk — Warm Firefly & Ember Trail
    FireflyTrail,
    /// 10 · Cinematic / Score — Starlight Constellation Score
    StarlightConstellation,
}

impl ProgressBarStyle {
    #[allow(dead_code)]
    pub const ALL: &'static [Self] = &[
        Self::BotanicalVine,
        Self::SilentPiano,
        Self::MoltenLava,
        Self::ElectricSpark,
        Self::LiquidWater,
        Self::VacuumTube,
        Self::Hydraulic808,
        Self::NeonHorizon,
        Self::FireflyTrail,
        Self::StarlightConstellation,
    ];

    /// Accent glow color used for the scrub playhead halo and hover tooltip border.
    pub const fn glow_color(self) -> Color32 {
        match self {
            Self::BotanicalVine => Color32::from_rgb(0x4A, 0xDE, 0x80),
            Self::SilentPiano => Color32::from_rgb(0xFB, 0xBF, 0x24),
            Self::MoltenLava => Color32::from_rgb(0xFF, 0x4D, 0x2E),
            Self::ElectricSpark => Color32::from_rgb(0x38, 0xBD, 0xF8),
            Self::LiquidWater => Color32::from_rgb(0x2D, 0xD4, 0xBF),
            Self::VacuumTube => Color32::from_rgb(0xFB, 0xBF, 0x24),
            Self::Hydraulic808 => Color32::from_rgb(0xFF, 0x3B, 0x5C),
            Self::NeonHorizon => Color32::from_rgb(0x06, 0xB6, 0xD4),
            Self::FireflyTrail => Color32::from_rgb(0xFB, 0xBF, 0x24),
            Self::StarlightConstellation => Color32::from_rgb(0xA7, 0x8B, 0xFA),
        }
    }

    /// Default estimated BPM for this genre family.
    pub const fn default_bpm(self) -> f32 {
        match self {
            Self::BotanicalVine => 72.0,
            Self::SilentPiano => 84.0,
            Self::MoltenLava => 148.0,
            Self::ElectricSpark => 128.0,
            Self::LiquidWater => 82.0,
            Self::VacuumTube => 96.0,
            Self::Hydraulic808 => 136.0,
            Self::NeonHorizon => 118.0,
            Self::FireflyTrail => 92.0,
            Self::StarlightConstellation => 78.0,
        }
    }

    #[allow(dead_code)]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::BotanicalVine => "Calm / Ambient · Growing Botanical Vine",
            Self::SilentPiano => "Classical / Piano · Silent Piano Key Roll",
            Self::MoltenLava => "Metal / Hard Rock · Molten Lava Fissure",
            Self::ElectricSpark => "Electronic / EDM · BPM Electric Spark Arc",
            Self::LiquidWater => "Lo-Fi / Chillhop · Flowing Liquid Water Wave",
            Self::VacuumTube => "Jazz / Soul · Warm Vacuum Tube Filament",
            Self::Hydraulic808 => "Hip-Hop / Trap · Hydraulic 808 Bass Equalizer",
            Self::NeonHorizon => "Synthwave / Retro · Neon Horizon Laser Grid",
            Self::FireflyTrail => "Acoustic / Folk · Warm Firefly & Ember Trail",
            Self::StarlightConstellation => "Cinematic / Score · Starlight Constellation Score",
        }
    }
}

/// Classification result pairing the chosen living progress bar style with estimated BPM.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackVibe {
    pub style: ProgressBarStyle,
    pub bpm: f32,
}

/// Classifies the active track by genre, mood, and BPM using track metadata (title, artists, album),
/// optional Explore mood/genre context, and real-time audio telemetry.
pub fn classify_track(
    track: Option<&Track>,
    mood_hint: Option<&str>,
    reactive: &ReactiveFrame,
) -> TrackVibe {
    let Some(track) = track else {
        return TrackVibe {
            style: ProgressBarStyle::NeonHorizon,
            bpm: 112.0,
        };
    };

    let mut haystack = String::with_capacity(160);
    haystack.push_str(&track.title.to_lowercase());
    haystack.push(' ');
    for a in &track.artists {
        haystack.push_str(&a.to_lowercase());
        haystack.push(' ');
    }
    if let Some(album) = &track.album {
        haystack.push_str(&album.to_lowercase());
        haystack.push(' ');
    }
    if let Some(hint) = mood_hint {
        haystack.push_str(&hint.to_lowercase());
        haystack.push(' ');
    }

    // Ordered keyword / artist / mood matching across all 10 genre families.
    let matched = match_keywords(&haystack);
    let style = if let Some(s) = matched {
        s
    } else if reactive.active && reactive.rms > 0.12 {
        // Audio-feature fallback when metadata has no genre cues:
        // heavy bass + heat -> 808 / Lava; bright highs -> Electric / Synth; smooth mid -> Water / Tube.
        if reactive.bass > 0.72 && reactive.heat > 0.55 {
            if reactive.high > 0.52 {
                ProgressBarStyle::MoltenLava
            } else {
                ProgressBarStyle::Hydraulic808
            }
        } else if reactive.high > 0.65 && reactive.rms > 0.55 {
            ProgressBarStyle::ElectricSpark
        } else if reactive.rms < 0.34 && reactive.bass < 0.35 {
            ProgressBarStyle::BotanicalVine
        } else if reactive.mid > reactive.bass * 1.15 && reactive.mid > reactive.high {
            ProgressBarStyle::VacuumTube
        } else {
            deterministic_style_from_id(&track.video_id)
        }
    } else {
        deterministic_style_from_id(&track.video_id)
    };

    // Modulate BPM subtly by track hash & live energy so tracks feel distinct.
    let hash = fnv1a_hash(&track.video_id);
    let bpm_jitter = ((hash % 17) as f32) - 8.0;
    let energy_bpm = if reactive.active {
        reactive.heat * 10.0
    } else {
        0.0
    };
    let bpm = (style.default_bpm() + bpm_jitter + energy_bpm).clamp(62.0, 174.0);

    TrackVibe { style, bpm }
}

fn match_keywords(text: &str) -> Option<ProgressBarStyle> {
    let checks: &[(ProgressBarStyle, &[&str])] = &[
        (
            ProgressBarStyle::MoltenLava,
            &[
                "metal", "hard rock", "punk", "grunge", "hardcore", "thrash", "rammstein",
                "mutter", "metallica", "slipknot", "system of a down", "linkin park", "nirvana",
                "cranberries", "zombie", "король и шут", "лесник", "анархист", "верная жена",
                "ария", "horror", "heavy", "iron maiden", "megadeth", "slayer", "pantera",
                "disturbed", "korn", "deftones", "rock",
            ],
        ),
        (
            ProgressBarStyle::NeonHorizon,
            &[
                "synthwave", "retrowave", "outrun", "cyberpunk", "vaporwave", "80s", "retro",
                "neon", "kavinsky", "midnight", "carpenter brut", "perturbator", "gunship",
                "edgerunners", "night city", "synth", "blade runner", "drive",
            ],
        ),
        (
            ProgressBarStyle::ElectricSpark,
            &[
                "edm", "electronic", "techno", "house", "dubstep", "dnb", "drum and bass",
                "trance", "electro", "club", "rave", "daft punk", "deadmau5", "skrillex",
                "avicii", "calvin harris", "flume", "odesza", "porter robinson", "phonk",
                "dance", "energize", "workout", "hyperpop",
            ],
        ),
        (
            ProgressBarStyle::Hydraulic808,
            &[
                "hip-hop", "hip hop", "trap", "rap", "808", "drill", "boom bap", "kendrick",
                "drake", "travis scott", "kanye", "eminem", "metro boomin", "playboi",
                "21 savage", "future", "rico nasty", "tokischa", "bad bunny", "reggaeton",
                "bass", "freestyle", "cypher",
            ],
        ),
        (
            ProgressBarStyle::SilentPiano,
            &[
                "classical", "piano", "sonata", "nocturne", "symphony", "concerto", "prelude",
                "etude", "chopin", "beethoven", "mozart", "bach", "debussy", "rachmaninoff",
                "ludovico einaudi", "yiruma", "max richter", "satie", "vivaldi", "tchaikovsky",
                "clavier", "opus",
            ],
        ),
        (
            ProgressBarStyle::LiquidWater,
            &[
                "lo-fi", "lofi", "chillhop", "chill", "study", "beats to", "nujabes", "j dilla",
                "sleepy", "rainy", "coffee", "midnight study", "downtempo", "trip-hop", "commute",
            ],
        ),
        (
            ProgressBarStyle::VacuumTube,
            &[
                "jazz", "soul", "r&b", "rnb", "blues", "funk", "bossa", "sax", "saxophone",
                "miles davis", "coltrane", "bill evans", "chet baker", "frank ocean", "sza",
                "erykah", "amy winehouse", "velvet", "swing", "motown", "neo-soul", "romance",
            ],
        ),
        (
            ProgressBarStyle::FireflyTrail,
            &[
                "acoustic", "folk", "unplugged", "indie folk", "country", "ballad", "campfire",
                "fingerstyle", "guitar", "bon iver", "fleet foxes", "phoebe bridgers", "hozier",
                "iron & wine", "sufjan", "singer-songwriter", "lumineers", "mumford",
            ],
        ),
        (
            ProgressBarStyle::StarlightConstellation,
            &[
                "cinematic", "score", "soundtrack", "ost", "orchestra", "epic", "hans zimmer",
                "interstellar", "john williams", "joe hisaishi", "thomas bergersen", "two steps",
                "gaming", "film", "trailer", "starlight", "constellation", "celestial", "cosmos",
                "planet of ice", "aurora",
            ],
        ),
        (
            ProgressBarStyle::BotanicalVine,
            &[
                "ambient", "calm", "meditation", "nature", "forest", "sleep", "relax", "zen",
                "drone", "brian eno", "tycho", "boards of canada", "botanical", "ethereal",
                "tranquil", "focus", "peaceful", "healing",
            ],
        ),
    ];

    for (style, words) in checks {
        for kw in *words {
            if text.contains(kw) {
                return Some(*style);
            }
        }
    }
    None
}

fn fnv1a_hash(s: &str) -> u32 {
    s.bytes()
        .fold(2166136261u32, |acc, b| acc.wrapping_mul(16777619) ^ b as u32)
}

fn deterministic_style_from_id(video_id: &str) -> ProgressBarStyle {
    let idx = (fnv1a_hash(video_id) as usize) % ProgressBarStyle::ALL.len();
    ProgressBarStyle::ALL[idx]
}

/// Parameters for painting a living genre-adaptive progress bar without clipping its 2.5D effects.
pub struct ProgressBarPaintParams<'a> {
    pub style: ProgressBarStyle,
    pub bpm: f32,
    pub progress: f32,
    pub buffered_frac: f32,
    pub hover_t: f32,
    pub drag_t: f32,
    pub is_playing: bool,
    pub animations_enabled: bool,
    pub time_secs: f64,
    pub palette: &'a AlbumPalette,
    pub reactive: &'a ReactiveFrame,
    /// Vertical headroom scale (`1.0` for bottom dock top-edge, `1.25` for fullscreen glass deck).
    pub visual_scale: f32,
}

/// Paints the active genre-adaptive 2.5D progress bar onto `painter` (typically an unclipped
/// Foreground/Overlay painter so leaves, embers, sparks, water droplets, 808 bars, fireflies,
/// and starlight break out freely above and below `line_rect`).
pub fn paint_genre_progress_bar(
    painter: &Painter,
    line_rect: Rect,
    params: &ProgressBarPaintParams<'_>,
) {
    if line_rect.width() < 12.0 {
        return;
    }

    let progress = params.progress.clamp(0.0, 1.0);
    let x0 = line_rect.min.x;
    let x1 = line_rect.max.x;
    let w = (x1 - x0).max(1.0);
    let cy = line_rect.center().y;
    let head_x = x0 + w * progress;
    let scale = params.visual_scale.clamp(0.75, 1.6);

    // Unclipped painter region so 2.5D elements float freely above and below the line.
    let unclipped_rect = line_rect.expand2(vec2(18.0, 26.0 * scale));
    let p = painter.with_clip_rect(unclipped_rect);

    let t = if params.animations_enabled && params.is_playing {
        params.time_secs as f32
    } else if params.animations_enabled {
        // Gentle slow drift even while paused so the 2.5D scene feels alive, or deterministic in screenshot
        (params.time_secs as f32) * 0.15
    } else {
        1.08
    };

    // Beat phase in [0, 1) synced to track BPM, reinforced by real audio-reactive energy.
    let beat_hz = (params.bpm / 60.0).clamp(1.0, 3.2);
    let beat_phase = (t * beat_hz).fract();
    let beat_pulse = (1.0 - beat_phase).powf(2.6);
    let energy = if params.reactive.active {
        ((params.reactive.bass * 0.65 + params.reactive.rms * 0.35 + params.reactive.drop_flash * 0.5)
            * params.reactive.intensity)
            .clamp(0.15, 1.35)
    } else if params.is_playing {
        0.35 + beat_pulse * 0.55
    } else {
        0.18
    };
    let bass_kick = if params.reactive.active {
        ((params.reactive.bass + params.reactive.drop_flash * 0.65) * params.reactive.intensity)
            .clamp(0.0, 1.4)
    } else if params.is_playing {
        beat_pulse * 0.85
    } else {
        0.1
    };
    let mid_swell = if params.reactive.active {
        (params.reactive.mid * params.reactive.intensity).clamp(0.0, 1.3)
    } else if params.is_playing {
        0.4 + 0.35 * (t * 1.9).sin().abs()
    } else {
        0.2
    };
    let high_sparkle = if params.reactive.active {
        (params.reactive.high * params.reactive.intensity).clamp(0.0, 1.3)
    } else if params.is_playing {
        0.35 + 0.45 * (t * 3.1).cos().abs()
    } else {
        0.2
    };

    // Subtle unplayed guide line (always visible so users can click/drag anywhere to seek)
    let guide_h = 1.6 + params.hover_t * 0.8;
    p.line_segment(
        [pos2(x0, cy), pos2(x1, cy)],
        Stroke::new(guide_h, theme::with_alpha(params.palette.border_strong, 125)),
    );
    if params.buffered_frac > progress + 0.01 {
        let bx = x0 + w * params.buffered_frac.clamp(progress, 1.0);
        p.line_segment(
            [pos2(head_x, cy), pos2(bx, cy)],
            Stroke::new(guide_h, theme::with_alpha(theme::TEXT_MUTED, 110)),
        );
    }

    match params.style {
        ProgressBarStyle::BotanicalVine => {
            paint_botanical_vine(&p, x0, x1, head_x, cy, t, energy, scale);
        }
        ProgressBarStyle::SilentPiano => {
            paint_silent_piano(&p, x0, x1, head_x, cy, t, energy, scale);
        }
        ProgressBarStyle::MoltenLava => {
            paint_molten_lava(&p, x0, x1, head_x, cy, t, bass_kick, scale);
        }
        ProgressBarStyle::ElectricSpark => {
            paint_electric_spark(&p, x0, x1, head_x, cy, t, beat_hz, bass_kick, scale);
        }
        ProgressBarStyle::LiquidWater => {
            paint_liquid_water(&p, x0, x1, head_x, cy, t, energy, scale);
        }
        ProgressBarStyle::VacuumTube => {
            paint_vacuum_tube(&p, x0, x1, head_x, cy, t, mid_swell, scale);
        }
        ProgressBarStyle::Hydraulic808 => {
            paint_hydraulic_808(&p, x0, x1, head_x, cy, t, bass_kick, scale);
        }
        ProgressBarStyle::NeonHorizon => {
            paint_neon_horizon(&p, x0, x1, head_x, cy, t, energy, scale);
        }
        ProgressBarStyle::FireflyTrail => {
            paint_firefly_trail(&p, x0, x1, head_x, cy, t, high_sparkle, scale);
        }
        ProgressBarStyle::StarlightConstellation => {
            paint_starlight_constellation(&p, x0, x1, head_x, cy, t, mid_swell, scale);
        }
    }

    // Clear, glowing vertical scrub playhead cap (always rendered on top for instant seek feedback)
    let glow = params.style.glow_color();
    let cap_h = (13.0 * scale + params.hover_t * 3.5 + params.drag_t * 1.5).clamp(11.0, 22.0);
    let cap_x = head_x.clamp(x0 + 3.0, x1 - 3.0);
    let cap_center = pos2(cap_x, cy);

    // Outer volumetric glow
    p.circle_filled(
        cap_center,
        cap_h * 0.72 + params.hover_t * 4.0,
        theme::with_alpha(glow, (55.0 + params.hover_t * 50.0 + energy * 25.0).min(155.0) as u8),
    );
    p.circle_filled(
        cap_center,
        cap_h * 0.42 + params.hover_t * 1.5,
        theme::with_alpha(glow, (115.0 + params.hover_t * 55.0).min(210.0) as u8),
    );
    theme::paint_fader_cap(
        &p,
        cap_center,
        cap_h,
        params.palette,
        glow,
        (params.hover_t + params.drag_t * 0.5).clamp(0.0, 1.0),
    );
}

/// Paints a floating monospace timestamp preview pill above the scrub bar on hover or drag.
pub fn paint_scrub_timestamp_pill(
    painter: &Painter,
    bar_rect: Rect,
    preview_x: f32,
    tip_text: &str,
    alpha: f32,
    accent: Color32,
    palette: &AlbumPalette,
) {
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.02 {
        return;
    }
    let tip_x = preview_x.clamp(bar_rect.left() + 30.0, bar_rect.right() - 30.0);
    let slide_y = (1.0 - a) * 3.0;
    let tip_rect = Rect::from_center_size(pos2(tip_x, bar_rect.center().y - 26.0 + slide_y), vec2(54.0, 22.0));
    let a_u8 = (a * 255.0).round() as u8;
    painter.rect_filled(
        tip_rect.translate(vec2(0.0, 2.0)),
        CornerRadius::same(7),
        Color32::from_black_alpha((a * 140.0).round() as u8),
    );
    painter.rect_filled(
        tip_rect,
        CornerRadius::same(7),
        theme::with_alpha(palette.bg_hover, a_u8),
    );
    painter.rect_stroke(
        tip_rect,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, theme::with_alpha(accent, a_u8)),
        StrokeKind::Inside,
    );
    painter.text(
        tip_rect.center(),
        Align2::CENTER_CENTER,
        tip_text,
        FontId::monospace(11.0),
        theme::with_alpha(theme::TEXT_PRIMARY, a_u8),
    );
}

// ============================================================================
// 01 · Calm / Ambient — Growing Botanical Vine
// ============================================================================

fn paint_botanical_vine(
    p: &Painter,
    x0: f32,
    _x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    energy: f32,
    scale: f32,
) {
    let filled_w = (head_x - x0).max(0.0);
    if filled_w < 2.0 {
        return;
    }

    let steps = ((filled_w / 7.0).ceil() as usize).clamp(8, 110);
    let mut stem_pts = Vec::with_capacity(steps + 1);
    let mut highlight_pts = Vec::with_capacity(steps + 1);

    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = x0 + filled_w * u;
        let wave = (x * 0.035 + t * 0.9).sin() * 2.8 * scale + (x * 0.08 - t * 0.6).cos() * 1.1 * scale;
        stem_pts.push(pos2(x, cy + wave));
        highlight_pts.push(pos2(x, cy + wave - 0.9));
    }

    // Soft emerald volumetric glow behind vine
    p.add(Shape::line(
        stem_pts.clone(),
        Stroke::new(6.5 * scale, Color32::from_rgba_unmultiplied(52, 211, 153, 34)),
    ));
    // Dark woody shadow underside
    let shadow_pts: Vec<Pos2> = stem_pts.iter().map(|pt| *pt + vec2(0.0, 1.5)).collect();
    p.add(Shape::line(
        shadow_pts,
        Stroke::new(2.8 * scale, Color32::from_rgba_unmultiplied(12, 42, 24, 195)),
    ));
    // Main organic stem
    p.add(Shape::line(
        stem_pts,
        Stroke::new(2.3 * scale, Color32::from_rgb(0x2E, 0x8B, 0x57)),
    ));
    // Specular mossy highlight
    p.add(Shape::line(
        highlight_pts,
        Stroke::new(0.9 * scale, Color32::from_rgb(0x6E, 0xE7, 0xB7)),
    ));

    // Sprouting 2.5D leaves breaking freely above & below the stem
    let spacing = 22.0 * scale;
    let leaf_count = (filled_w / spacing) as usize;
    for i in 0..leaf_count {
        let lx = x0 + (i as f32 + 0.6) * spacing;
        if lx > head_x - 4.0 {
            break;
        }
        // Smooth sprout-in near the growing tip
        let sprout = ((head_x - lx) / (spacing * 1.4)).clamp(0.15, 1.0);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let stem_y = cy + (lx * 0.035 + t * 0.9).sin() * 2.8 * scale;
        let sway = (t * 1.6 + i as f32 * 1.3).sin() * 0.16 * (0.7 + energy * 0.5);
        let angle = side * (0.68 + ((i * 7) % 5) as f32 * 0.08) + sway;
        let len = (10.5 + (i % 3) as f32 * 2.2) * scale * sprout;
        let wid = len * 0.44;

        let dir = vec2(angle.cos(), angle.sin());
        let perp = vec2(-dir.y, dir.x);
        let base = pos2(lx, stem_y);
        let tip = base + dir * len;
        let mid = base + dir * (len * 0.52);

        let leaf_poly = vec![
            base,
            mid + perp * wid,
            tip,
            mid - perp * wid,
        ];
        // 2.5D shadow + shaded emerald body + light top half + central vein
        let shadow_poly: Vec<Pos2> = leaf_poly.iter().map(|pt| *pt + vec2(0.0, 1.8)).collect();
        p.add(Shape::convex_polygon(
            shadow_poly,
            Color32::from_black_alpha(90),
            Stroke::NONE,
        ));
        p.add(Shape::convex_polygon(
            leaf_poly,
            Color32::from_rgb(0x22, 0x7A, 0x4B),
            Stroke::new(0.7_f32, Color32::from_rgb(0x4A, 0xDE, 0x80)),
        ));
        let top_half = vec![base, mid + perp * wid, tip];
        p.add(Shape::convex_polygon(
            top_half,
            Color32::from_rgba_unmultiplied(110, 231, 183, 105),
            Stroke::NONE,
        ));
        p.line_segment(
            [base, tip],
            Stroke::new(0.75_f32, Color32::from_rgba_unmultiplied(187, 247, 208, 175)),
        );
    }
}

// ============================================================================
// 02 · Classical / Piano — Silent Piano Key Roll
// ============================================================================

fn paint_silent_piano(
    p: &Painter,
    x0: f32,
    x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    energy: f32,
    scale: f32,
) {
    let w = (x1 - x0).max(1.0);
    let key_w = (8.5 * scale).clamp(6.5, 11.0);
    let key_h = (15.0 * scale).clamp(12.0, 22.0);
    let count = (w / key_w).floor() as usize;
    if count < 4 {
        return;
    }
    let actual_key_w = w / count as f32;
    let top_y = cy - key_h * 0.5;

    // Warm amber glow behind played keys
    if head_x > x0 + 2.0 {
        let glow_rect = Rect::from_min_max(
            pos2(x0, top_y - 3.0),
            pos2(head_x, top_y + key_h + 3.0),
        );
        p.rect_filled(
            glow_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(251, 191, 36, 36),
        );
    }

    // Pass 1: White ivory keys
    for i in 0..count {
        let kx = x0 + i as f32 * actual_key_w;
        let kcx = kx + actual_key_w * 0.5;
        let played = kcx <= head_x;
        let dist = (kcx - head_x).abs();
        let near_head = (1.0 - dist / (actual_key_w * 3.2)).clamp(0.0, 1.0);
        // Subtle animated key press near the scrub needle
        let press_wave = ((t * 5.2 + i as f32 * 1.9).sin() * 0.5 + 0.5) * near_head * (0.6 + energy * 0.5);
        let dip_y = press_wave * 2.8 * scale;

        let kr = Rect::from_min_size(
            pos2(kx + 0.5, top_y + dip_y),
            vec2((actual_key_w - 1.0).max(2.0), key_h),
        );

        let (top_col, bot_col, border_col) = if played {
            let warm = theme::blend_rgb(
                Color32::from_rgb(0xFE, 0xF3, 0xC7),
                Color32::from_rgb(0xFB, 0xBF, 0x24),
                0.35 + near_head * 0.5,
            );
            let shade = theme::blend_rgb(
                Color32::from_rgb(0xD9, 0x77, 0x06),
                Color32::from_rgb(0xF5, 0x9E, 0x0B),
                0.55,
            );
            (warm, shade, Color32::from_rgb(0x92, 0x40, 0x0E))
        } else {
            (
                Color32::from_rgb(0x28, 0x2C, 0x38),
                Color32::from_rgb(0x18, 0x1B, 0x24),
                Color32::from_rgb(0x0E, 0x10, 0x16),
            )
        };

        theme::paint_rounded_gradient_rect(
            p,
            kr,
            1.5,
            top_col,
            top_col,
            bot_col,
            Stroke::new(0.7_f32, border_col),
        );
    }

    // Pass 2: Raised 2.5D black sharp/flat keys (skip positions 2 & 6 in each 7-key octave)
    let black_w = (actual_key_w * 0.62).max(2.5);
    let black_h = key_h * 0.58;
    for i in 0..count.saturating_sub(1) {
        let note_in_oct = i % 7;
        if note_in_oct == 2 || note_in_oct == 6 {
            continue;
        }
        let bx = x0 + (i as f32 + 1.0) * actual_key_w - black_w * 0.5;
        let bcx = bx + black_w * 0.5;
        let played = bcx <= head_x;
        let near = (1.0 - (bcx - head_x).abs() / (actual_key_w * 2.5)).clamp(0.0, 1.0);
        let dip_y = near * 1.8 * scale;

        let br = Rect::from_min_size(pos2(bx, top_y + dip_y), vec2(black_w, black_h));
        let fill = if played {
            theme::blend_rgb(
                Color32::from_rgb(0x2A, 0x1C, 0x10),
                Color32::from_rgb(0xB4, 0x53, 0x09),
                near * 0.75,
            )
        } else {
            Color32::from_rgb(0x0B, 0x0D, 0x12)
        };
        p.rect_filled(br, CornerRadius::same(1), fill);
        p.rect_stroke(
            br,
            CornerRadius::same(1),
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 220, 140, if played { 75 } else { 20 })),
            StrokeKind::Inside,
        );
    }
}

// ============================================================================
// 03 · Metal / Hard Rock — Molten Lava Fissure
// ============================================================================

fn paint_molten_lava(
    p: &Painter,
    x0: f32,
    x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    bass_kick: f32,
    scale: f32,
) {
    // Faint dark obsidian crack ahead of playhead
    let unplayed_steps = 16usize;
    let mut crack_pts = Vec::with_capacity(unplayed_steps + 1);
    for i in 0..=unplayed_steps {
        let u = i as f32 / unplayed_steps as f32;
        let x = head_x + (x1 - head_x).max(0.0) * u;
        let jag = ((x * 0.09).sin() * 2.2 + (x * 0.21).cos() * 1.1) * scale;
        crack_pts.push(pos2(x, cy + jag));
    }
    if x1 > head_x + 4.0 {
        p.add(Shape::line(
            crack_pts,
            Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(45, 24, 24, 150)),
        ));
    }

    let filled_w = (head_x - x0).max(0.0);
    if filled_w < 2.0 {
        return;
    }

    let steps = ((filled_w / 6.0).ceil() as usize).clamp(8, 110);
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = x0 + filled_w * u;
        let flow = (x * 0.055 - t * 3.4).sin() * 2.1 * scale
            + (x * 0.14 + t * 2.1).cos() * 1.0 * scale;
        pts.push(pos2(x, cy + flow));
    }

    // Layered volumetric heat haze + crimson magma + bright molten core
    p.add(Shape::line(
        pts.clone(),
        Stroke::new(
            (11.0 + bass_kick * 4.0) * scale,
            Color32::from_rgba_unmultiplied(239, 68, 68, (46.0 + bass_kick * 36.0).min(115.0) as u8),
        ),
    ));
    p.add(Shape::line(
        pts.clone(),
        Stroke::new(5.8 * scale, Color32::from_rgb(0xD9, 0x26, 0x26)),
    ));
    p.add(Shape::line(
        pts.clone(),
        Stroke::new(3.2 * scale, Color32::from_rgb(0xFF, 0x6B, 0x1A)),
    ));
    p.add(Shape::line(
        pts,
        Stroke::new(1.3 * scale, Color32::from_rgb(0xFE, 0xF0, 0x8A)),
    ));

    // Rising glowing embers breaking freely above the lava line on heavy beats
    let ember_count = ((filled_w / 24.0) as usize).clamp(4, 22);
    for i in 0..ember_count {
        let fi = i as f32;
        let life = ((t * (0.65 + (i % 4) as f32 * 0.18) + fi * 0.37).fract() + 1.0).fract();
        let ex = x0 + ((fi * 37.3 + t * 14.0) % filled_w.max(1.0));
        let rise = life * (14.0 + bass_kick * 9.0) * scale;
        let drift = (t * 2.8 + fi * 2.1).sin() * 4.5 * scale;
        let ey = cy - 2.0 - rise;
        let alpha = ((1.0 - life).powf(1.3) * (175.0 + bass_kick * 75.0)).clamp(0.0, 255.0) as u8;
        let r = (1.1 + (1.0 - life) * 1.4 + bass_kick * 0.5) * scale;
        let col = if i % 3 == 0 {
            Color32::from_rgba_unmultiplied(254, 240, 138, alpha)
        } else {
            Color32::from_rgba_unmultiplied(255, 115, 45, alpha)
        };
        p.circle_filled(pos2(ex + drift, ey), r * 1.9, theme::with_alpha(col, alpha / 3));
        p.circle_filled(pos2(ex + drift, ey), r, col);
    }
}

// ============================================================================
// 04 · Electronic / EDM — BPM Electric Spark Arc
// ============================================================================

fn paint_electric_spark(
    p: &Painter,
    x0: f32,
    _x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    beat_hz: f32,
    bass_kick: f32,
    scale: f32,
) {
    let filled_w = (head_x - x0).max(0.0);
    if filled_w < 2.0 {
        return;
    }

    // Quantized high-voltage jitter frame so lightning snaps crisply in sync with BPM
    let frame_seed = (t * beat_hz * 6.0).floor();
    let steps = ((filled_w / 8.0).ceil() as usize).clamp(8, 96);
    let mut main_arc = Vec::with_capacity(steps + 1);
    let mut sub_arc = Vec::with_capacity(steps + 1);

    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = x0 + filled_w * u;
        let env = (u * PI).sin().powf(0.45).max(0.18);
        let n1 = ((i as f32 * 12.9898 + frame_seed * 78.233).sin() * 43_758.547).fract() * 2.0 - 1.0;
        let n2 = ((i as f32 * 39.346 + frame_seed * 11.135).sin() * 24_634.635).fract() * 2.0 - 1.0;
        let amp = (5.5 + bass_kick * 5.5) * scale * env;
        main_arc.push(pos2(x, cy + n1 * amp));
        sub_arc.push(pos2(x, cy + n2 * amp * 0.65));
    }

    // Outer plasma glow
    p.add(Shape::line(
        main_arc.clone(),
        Stroke::new(
            (8.0 + bass_kick * 4.0) * scale,
            Color32::from_rgba_unmultiplied(56, 189, 248, 52),
        ),
    ));
    // Secondary plasma filament
    p.add(Shape::line(
        sub_arc,
        Stroke::new(1.2 * scale, Color32::from_rgba_unmultiplied(125, 211, 252, 165)),
    ));
    // Primary bright electric bolt + hot white core
    p.add(Shape::line(
        main_arc.clone(),
        Stroke::new(2.4 * scale, Color32::from_rgb(0x38, 0xBD, 0xF8)),
    ));
    p.add(Shape::line(
        main_arc,
        Stroke::new(1.1 * scale, Color32::from_rgb(0xE0, 0xF2, 0xFE)),
    ));

    // Radial electric sparks firing freely around the playhead in sync with BPM
    let spark_count = 10usize;
    let burst = 0.55 + bass_kick * 0.9;
    for i in 0..spark_count {
        let fi = i as f32;
        let angle = (fi / spark_count as f32) * TAU + frame_seed * 0.7;
        let r0 = 3.5 * scale;
        let r1 = (9.0 + ((i * 5) % 4) as f32 * 3.5) * scale * burst;
        let p0 = pos2(head_x + angle.cos() * r0, cy + angle.sin() * r0);
        let p1 = pos2(head_x + angle.cos() * r1, cy + angle.sin() * r1);
        let a = (130.0 + bass_kick * 110.0).min(255.0) as u8;
        p.line_segment(
            [p0, p1],
            Stroke::new(1.1 * scale, Color32::from_rgba_unmultiplied(186, 230, 253, a)),
        );
    }
}

// ============================================================================
// 05 · Lo-Fi / Chillhop — Flowing Liquid Water Wave
// ============================================================================

fn paint_liquid_water(
    p: &Painter,
    x0: f32,
    _x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    energy: f32,
    scale: f32,
) {
    let filled_w = (head_x - x0).max(0.0);
    if filled_w < 2.0 {
        return;
    }

    let steps = ((filled_w / 6.0).ceil() as usize).clamp(10, 120);
    let mut wave1 = Vec::with_capacity(steps + 1);
    let mut wave2 = Vec::with_capacity(steps + 1);
    let mut crest = Vec::with_capacity(steps + 1);

    let amp = (3.8 + energy * 3.2) * scale;
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = x0 + filled_w * u;
        let y1 = cy + (x * 0.042 - t * 2.6).sin() * amp + (x * 0.095 - t * 1.7).cos() * amp * 0.35;
        let y2 = cy + (x * 0.036 - t * 2.1 + 1.4).sin() * (amp * 0.72);
        wave1.push(pos2(x, y1));
        wave2.push(pos2(x, y2));
        crest.push(pos2(x, y1 - 1.3 * scale));
    }

    // Translucent cyan-teal water body glow
    p.add(Shape::line(
        wave1.clone(),
        Stroke::new(9.5 * scale, Color32::from_rgba_unmultiplied(6, 182, 212, 42)),
    ));
    // Secondary deeper teal under-stream
    p.add(Shape::line(
        wave2,
        Stroke::new(3.0 * scale, Color32::from_rgba_unmultiplied(20, 184, 166, 145)),
    ));
    // Primary translucent turquoise wave
    p.add(Shape::line(
        wave1,
        Stroke::new(3.6 * scale, Color32::from_rgba_unmultiplied(45, 212, 191, 220)),
    ));
    // Specular foam highlight along wave crests
    p.add(Shape::line(
        crest,
        Stroke::new(1.1 * scale, Color32::from_rgba_unmultiplied(204, 251, 241, 215)),
    ));

    // Floating translucent water droplets breaking above crests
    let drop_count = ((filled_w / 32.0) as usize).clamp(3, 16);
    for i in 0..drop_count {
        let fi = i as f32;
        let phase = (t * 0.9 + fi * 0.61).fract();
        let dx = x0 + ((fi * 43.7 + t * 22.0) % filled_w.max(1.0));
        let arc_y = (phase * PI).sin() * (9.0 + energy * 5.0) * scale;
        let dy = cy - 3.0 - arc_y;
        let r = (1.2 + (1.0 - phase) * 1.1) * scale;
        let a = ((phase * PI).sin() * 210.0).clamp(0.0, 230.0) as u8;
        p.circle_filled(pos2(dx, dy), r * 1.6, Color32::from_rgba_unmultiplied(45, 212, 191, a / 3));
        p.circle_filled(pos2(dx, dy), r, Color32::from_rgba_unmultiplied(204, 251, 241, a));
    }
}

// ============================================================================
// 06 · Jazz / Soul — Warm Vacuum Tube Filament
// ============================================================================

fn paint_vacuum_tube(
    p: &Painter,
    x0: f32,
    x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    mid_swell: f32,
    scale: f32,
) {
    let w = (x1 - x0).max(1.0);
    let coil_amp = (6.2 * scale).clamp(4.5, 9.5);
    let pitch = (5.2 * scale).max(3.8);
    let samples = ((w / 1.8).ceil() as usize).clamp(24, 340);

    let mut heated_pts = Vec::with_capacity(samples);
    let mut cool_pts = Vec::with_capacity(samples);

    for i in 0..=samples {
        let u = i as f32 / samples as f32;
        let x = x0 + w * u;
        let env = 1.0 - ((u - 0.5).abs() * 0.25);
        let y = cy + ((x - x0) / pitch * TAU).sin() * coil_amp * env;
        if x <= head_x {
            heated_pts.push(pos2(x, y));
        } else {
            cool_pts.push(pos2(x, y));
        }
    }

    // Unheated dark tungsten coil ahead of playhead
    if cool_pts.len() >= 2 {
        p.add(Shape::line(
            cool_pts,
            Stroke::new(1.1 * scale, Color32::from_rgba_unmultiplied(110, 118, 134, 85)),
        ));
    }

    // Heated coiled filament with pulsing warm amber-orange tube glow on horn/vocal swells
    if heated_pts.len() >= 2 {
        let swell = 0.72 + mid_swell * 0.5 + (t * 2.4).sin() * 0.08;
        let outer_a = (46.0 * swell).clamp(24.0, 105.0) as u8;
        let mid_a = (135.0 * swell).clamp(90.0, 225.0) as u8;
        p.add(Shape::line(
            heated_pts.clone(),
            Stroke::new(10.0 * scale, Color32::from_rgba_unmultiplied(245, 158, 11, outer_a)),
        ));
        p.add(Shape::line(
            heated_pts.clone(),
            Stroke::new(3.6 * scale, Color32::from_rgba_unmultiplied(251, 146, 60, mid_a)),
        ));
        p.add(Shape::line(
            heated_pts,
            Stroke::new(1.35 * scale, Color32::from_rgb(0xFE, 0xF0, 0x8A)),
        ));
    }
}

// ============================================================================
// 07 · Hip-Hop / Trap — Hydraulic 808 Bass Equalizer
// ============================================================================

fn paint_hydraulic_808(
    p: &Painter,
    x0: f32,
    x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    bass_kick: f32,
    scale: f32,
) {
    let w = (x1 - x0).max(1.0);
    let step = (9.0 * scale).clamp(7.0, 12.0);
    let bar_w = (step * 0.62).max(3.5);
    let count = (w / step).floor() as usize;

    for i in 0..count {
        let bx = x0 + i as f32 * step + (step - bar_w) * 0.5;
        let bcx = bx + bar_w * 0.5;
        if bcx > head_x {
            // Unplayed machined dash ticks
            let dash = Rect::from_center_size(pos2(bcx, cy), vec2(bar_w, 2.2 * scale));
            p.rect_filled(dash, CornerRadius::same(1), Color32::from_rgba_unmultiplied(78, 86, 104, 120));
            continue;
        }

        let fi = i as f32;
        let dist_from_head = ((head_x - bcx) / 90.0).clamp(0.0, 1.0);
        let head_punch = 1.0 - dist_from_head * 0.35;
        let wave = ((t * 5.8 + fi * 0.85).sin() * 0.5 + 0.5) * 0.55
            + ((fi * 1.73).cos() * 0.5 + 0.5) * 0.45;
        let bar_h = ((4.5 + wave * 11.0 + bass_kick * 10.5 * head_punch) * scale).clamp(4.0, 26.0 * scale);
        let bar_rect = Rect::from_center_size(pos2(bcx, cy), vec2(bar_w, bar_h));

        let is_chrome = i % 3 == 2;
        if is_chrome {
            // Machined brushed-chrome piston bar
            theme::paint_rounded_gradient_rect(
                p,
                bar_rect,
                1.5,
                Color32::from_rgb(0xF1, 0xF5, 0xF9),
                Color32::from_rgb(0xE2, 0xE8, 0xF0),
                Color32::from_rgb(0x64, 0x74, 0x8B),
                Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 110)),
            );
        } else {
            // Glowing hydraulic crimson bar
            p.rect_filled(
                bar_rect.expand(1.8),
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(255, 59, 92, (48.0 + bass_kick * 45.0).min(120.0) as u8),
            );
            theme::paint_rounded_gradient_rect(
                p,
                bar_rect,
                1.5,
                Color32::from_rgb(0xFF, 0x6B, 0x86),
                Color32::from_rgb(0xFF, 0x3B, 0x5C),
                Color32::from_rgb(0x9F, 0x12, 0x39),
                Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 180, 196, 110)),
            );
        }
    }
}

// ============================================================================
// 08 · Synthwave / Retro — Neon Horizon Laser Grid
// ============================================================================

fn paint_neon_horizon(
    p: &Painter,
    x0: f32,
    x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    energy: f32,
    scale: f32,
) {
    let w = (x1 - x0).max(1.0);
    // Perspective retro horizon grid lines fanning beneath the beam
    let grid_bot = cy + 12.0 * scale;
    let vanish_x = x0 + w * 0.5;
    let tick_count = 16usize;
    for i in 0..=tick_count {
        let u = i as f32 / tick_count as f32;
        let top_x = x0 + w * u;
        let spread = (top_x - vanish_x) * 1.45;
        let bot_x = vanish_x + spread;
        let lit = top_x <= head_x;
        let col = if lit {
            Color32::from_rgba_unmultiplied(139, 92, 246, 78)
        } else {
            Color32::from_rgba_unmultiplied(71, 85, 105, 42)
        };
        p.line_segment([pos2(top_x, cy + 1.5), pos2(bot_x, grid_bot)], Stroke::new(0.8_f32, col));
    }
    // Scrolling horizontal perspective scanlines
    for row in 1..=2 {
        let phase = ((t * 0.45 + row as f32 * 0.5).fract() + 1.0).fract();
        let ry = cy + 2.0 + phase * phase * 10.0 * scale;
        let a = ((1.0 - phase) * 75.0).round() as u8;
        p.line_segment(
            [pos2(x0, ry), pos2(head_x, ry)],
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(6, 182, 212, a)),
        );
    }

    // Magenta -> Violet -> Cyan glowing laser beam
    let filled_w = (head_x - x0).max(0.0);
    if filled_w < 2.0 {
        return;
    }
    let segs = 20usize;
    let magenta = Color32::from_rgb(0xEC, 0x48, 0x99);
    let violet = Color32::from_rgb(0x8B, 0x5C, 0xF6);
    let cyan = Color32::from_rgb(0x06, 0xB6, 0xD4);
    for i in 0..segs {
        let u0 = i as f32 / segs as f32;
        let u1 = (i + 1) as f32 / segs as f32;
        let sx0 = x0 + filled_w * u0;
        let sx1 = x0 + filled_w * u1;
        let um = (u0 + u1) * 0.5;
        let col = if um < 0.5 {
            theme::blend_rgb(magenta, violet, um * 2.0)
        } else {
            theme::blend_rgb(violet, cyan, (um - 0.5) * 2.0)
        };
        p.line_segment(
            [pos2(sx0, cy), pos2(sx1, cy)],
            Stroke::new((9.0 + energy * 3.0) * scale, theme::with_alpha(col, 48)),
        );
        p.line_segment([pos2(sx0, cy), pos2(sx1, cy)], Stroke::new(3.2 * scale, col));
        p.line_segment(
            [pos2(sx0, cy), pos2(sx1, cy)],
            Stroke::new(1.1 * scale, Color32::from_rgba_unmultiplied(240, 249, 255, 220)),
        );
    }
}

// ============================================================================
// 09 · Acoustic / Folk — Warm Firefly & Ember Trail
// ============================================================================

fn paint_firefly_trail(
    p: &Painter,
    x0: f32,
    _x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    high_sparkle: f32,
    scale: f32,
) {
    let filled_w = (head_x - x0).max(0.0);
    if filled_w < 2.0 {
        return;
    }

    // Soft warm amber mist + golden luminous core trail
    p.line_segment(
        [pos2(x0, cy), pos2(head_x, cy)],
        Stroke::new(10.0 * scale, Color32::from_rgba_unmultiplied(245, 158, 11, 40)),
    );
    p.line_segment(
        [pos2(x0, cy), pos2(head_x, cy)],
        Stroke::new(3.4 * scale, Color32::from_rgb(0xF5, 0x9E, 0x0B)),
    );
    p.line_segment(
        [pos2(x0, cy), pos2(head_x, cy)],
        Stroke::new(1.2 * scale, Color32::from_rgb(0xFE, 0xF3, 0xC7)),
    );

    // Floating golden fireflies drifting upward & twinkling on acoustic strums
    let count = ((filled_w / 18.0) as usize).clamp(5, 28);
    for i in 0..count {
        let fi = i as f32;
        let phase = (t * (0.42 + (i % 5) as f32 * 0.11) + fi * 0.29).fract();
        let fx = x0 + ((fi * 29.7 + (t * 8.0 + fi).sin() * 6.0).abs() % filled_w.max(1.0));
        let vertical = if i % 4 == 0 { 1.0 } else { -1.0 };
        let fy = cy + vertical * (2.5 + phase * (13.0 + high_sparkle * 7.0) * scale);
        let twinkle = ((t * 4.5 + fi * 2.3).sin() * 0.5 + 0.5).powf(1.4);
        let fade = (phase * PI).sin();
        let alpha = (fade * (120.0 + twinkle * 135.0)).clamp(0.0, 255.0) as u8;
        let r = (1.1 + twinkle * 1.4) * scale;

        p.circle_filled(
            pos2(fx, fy),
            r * 3.0,
            Color32::from_rgba_unmultiplied(251, 191, 36, alpha / 4),
        );
        p.circle_filled(
            pos2(fx, fy),
            r,
            Color32::from_rgba_unmultiplied(254, 243, 199, alpha),
        );
    }
}

// ============================================================================
// 10 · Cinematic / Score — Starlight Constellation Score
// ============================================================================

fn paint_starlight_constellation(
    p: &Painter,
    x0: f32,
    x1: f32,
    head_x: f32,
    cy: f32,
    t: f32,
    mid_swell: f32,
    scale: f32,
) {
    let w = (x1 - x0).max(1.0);
    let node_count = ((w / (36.0 * scale)).round() as usize).clamp(7, 22);
    let mut nodes = Vec::with_capacity(node_count);

    for i in 0..node_count {
        let u = i as f32 / (node_count - 1).max(1) as f32;
        let nx = x0 + w * u;
        let pattern = ((i as f32 * 2.15).sin() * 0.65 + (i as f32 * 0.9).cos() * 0.35)
            * (9.5 * scale);
        let breathe = (t * 1.1 + i as f32 * 0.8).sin() * 1.2 * scale;
        nodes.push(pos2(nx, cy + pattern + breathe));
    }

    // Connect constellation segments (lit indigo-white up to playhead, faint slate ahead)
    for pair in nodes.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if b.x <= head_x {
            p.line_segment(
                [a, b],
                Stroke::new(4.2 * scale, Color32::from_rgba_unmultiplied(167, 139, 250, 44)),
            );
            p.line_segment(
                [a, b],
                Stroke::new(1.3 * scale, Color32::from_rgba_unmultiplied(224, 231, 255, 205)),
            );
        } else if a.x < head_x {
            let frac = ((head_x - a.x) / (b.x - a.x).max(0.01)).clamp(0.0, 1.0);
            let mid = pos2(a.x + (b.x - a.x) * frac, a.y + (b.y - a.y) * frac);
            p.line_segment(
                [a, mid],
                Stroke::new(1.4 * scale, Color32::from_rgba_unmultiplied(224, 231, 255, 215)),
            );
            p.line_segment(
                [mid, b],
                Stroke::new(0.8 * scale, Color32::from_rgba_unmultiplied(148, 163, 184, 55)),
            );
        } else {
            p.line_segment(
                [a, b],
                Stroke::new(0.8 * scale, Color32::from_rgba_unmultiplied(148, 163, 184, 52)),
            );
        }
    }

    // Star nodes + 4-point starlight flares
    for (i, &pt) in nodes.iter().enumerate() {
        let lit = pt.x <= head_x;
        let twinkle = 0.7 + 0.3 * (t * 3.0 + i as f32 * 1.7).sin();
        if lit {
            let r = (2.1 + mid_swell * 1.1) * scale * twinkle;
            p.circle_filled(pt, r * 3.1, Color32::from_rgba_unmultiplied(167, 139, 250, 58));
            p.circle_filled(pt, r, Color32::from_rgb(0xEE, 0xF2, 0xFF));
            let flare = r * 2.8;
            let flare_stroke = Stroke::new(0.9 * scale, Color32::from_rgba_unmultiplied(224, 231, 255, 190));
            p.line_segment([pos2(pt.x - flare, pt.y), pos2(pt.x + flare, pt.y)], flare_stroke);
            p.line_segment([pos2(pt.x, pt.y - flare), pos2(pt.x, pt.y + flare)], flare_stroke);
        } else {
            p.circle_filled(pt, 1.5 * scale, Color32::from_rgba_unmultiplied(148, 163, 184, 110));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_track(id: &str, title: &str, artist: &str, album: Option<&str>) -> Track {
        Track {
            video_id: id.into(),
            title: title.into(),
            artists: vec![artist.into()],
            album: album.map(str::to_owned),
            ..Track::default()
        }
    }

    #[test]
    fn classifies_all_ten_genre_styles_from_metadata() {
        let idle = ReactiveFrame::default();
        let cases = [
            (
                mk_track("1", "Forest Breath", "Brian Eno", Some("Ambient Works")),
                ProgressBarStyle::BotanicalVine,
            ),
            (
                mk_track("2", "Nocturne Op. 9 No. 2", "Chopin", Some("Piano Classics")),
                ProgressBarStyle::SilentPiano,
            ),
            (
                mk_track("3", "Mutter", "Rammstein", Some("Mutter")),
                ProgressBarStyle::MoltenLava,
            ),
            (
                mk_track("4", "Strobe", "Deadmau5", Some("EDM Essentials")),
                ProgressBarStyle::ElectricSpark,
            ),
            (
                mk_track("5", "Rainy Coffee", "Chillhop Beats", Some("Lo-Fi Study")),
                ProgressBarStyle::LiquidWater,
            ),
            (
                mk_track("6", "Blue in Green", "Miles Davis", Some("Kind of Blue")),
                ProgressBarStyle::VacuumTube,
            ),
            (
                mk_track("7", "HUMBLE.", "Kendrick Lamar", Some("DAMN.")),
                ProgressBarStyle::Hydraulic808,
            ),
            (
                mk_track("8", "Nightcall", "Kavinsky", Some("OutRun Synthwave")),
                ProgressBarStyle::NeonHorizon,
            ),
            (
                mk_track("9", "Holocene", "Bon Iver", Some("Acoustic Folk")),
                ProgressBarStyle::FireflyTrail,
            ),
            (
                mk_track("10", "Cornfield Chase", "Hans Zimmer", Some("Interstellar OST")),
                ProgressBarStyle::StarlightConstellation,
            ),
        ];

        for (track, expected) in cases {
            let vibe = classify_track(Some(&track), None, &idle);
            assert_eq!(
                vibe.style, expected,
                "track '{}' by {:?} misclassified as {:?}",
                track.title, track.artists, vibe.style
            );
            assert!((62.0..=174.0).contains(&vibe.bpm));
        }
    }

    #[test]
    fn fallback_classification_is_deterministic_per_video_id() {
        let idle = ReactiveFrame::default();
        let track = mk_track("abc123xyz", "Untitled Track", "Unknown", None);
        let a = classify_track(Some(&track), None, &idle);
        let b = classify_track(Some(&track), None, &idle);
        assert_eq!(a, b);
    }
}
