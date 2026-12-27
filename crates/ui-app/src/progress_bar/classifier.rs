use egui::Color32;
use serde::{Deserialize, Serialize};
use ytm_api::TrackMetaHints;
use ytm_core::Track;

/// The looks of the custom progress bar, one per family of music.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ProgressGenre {
    /// 01 · Calm / Ambient — a garden that grows with the song
    CalmAmbient,
    /// 02 · Classical / Piano — a keyboard playing the real notes
    ClassicalPiano,
    /// 03 · Metal / Hard Rock — molten rock
    MetalHardRock,
    /// 04 · Electronic / EDM — lightning
    ElectronicEdm,
    /// 05 · Lo-Fi / Chillhop — a pond in the rain
    LofiChillhop,
    /// 06 · Jazz / Soul — a glowing tube and smoke
    JazzSoul,
    /// 07 · Hip-Hop / Rap / Trap — chrome pistons on 808 hydraulics
    HipHopTrap,
    /// 08 · Synthwave / Retro — laser over a neon landscape
    #[default]
    SynthwaveRetro,
    /// 09 · Acoustic / Folk — strings, grass and fireflies
    AcousticFolk,
    /// 10 · Cinematic / Score — constellations and star dust
    CinematicScore,
    /// 11 · Chiptune / 8-bit — a ship on a pixel sea
    ChiptunePixel,
    /// 12 · Goth / Darkwave / Emo — candles in graveyard fog
    GothDarkwave,
    /// 13 · Pop / K-Pop / Latin — jelly, bubbles and confetti
    PopDance,
}

impl ProgressGenre {
    pub const ALL: &'static [Self] = &[
        Self::CalmAmbient,
        Self::ClassicalPiano,
        Self::MetalHardRock,
        Self::ElectronicEdm,
        Self::LofiChillhop,
        Self::JazzSoul,
        Self::HipHopTrap,
        Self::SynthwaveRetro,
        Self::AcousticFolk,
        Self::CinematicScore,
        Self::ChiptunePixel,
        Self::GothDarkwave,
        Self::PopDance,
    ];

    /// Position in [`Self::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Styles with a strong flavour of their own are only used when something speaks for them.
    const fn suits_unknown_songs(self) -> bool {
        !matches!(self, Self::ChiptunePixel | Self::GothDarkwave)
    }

    pub const fn from_index(idx: usize) -> Self {
        Self::ALL[idx % Self::ALL.len()]
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::CalmAmbient => "Garden",
            Self::ClassicalPiano => "Piano",
            Self::MetalHardRock => "Lava",
            Self::ElectronicEdm => "Electric",
            Self::LofiChillhop => "Water",
            Self::JazzSoul => "Smoke",
            Self::HipHopTrap => "808",
            Self::SynthwaveRetro => "Laser",
            Self::AcousticFolk => "Firefly",
            Self::CinematicScore => "Stars",
            Self::ChiptunePixel => "Pixel",
            Self::GothDarkwave => "Goth",
            Self::PopDance => "Candy",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::CalmAmbient => "01 · Calm / Ambient — Growing Garden",
            Self::ClassicalPiano => "02 · Classical / Piano — Playing Keys",
            Self::MetalHardRock => "03 · Metal / Hard Rock — Molten Lava",
            Self::ElectronicEdm => "04 · Electronic / EDM — Lightning",
            Self::LofiChillhop => "05 · Lo-Fi / Chillhop — Pond in the Rain",
            Self::JazzSoul => "06 · Jazz / Soul — Tube Glow & Smoke",
            Self::HipHopTrap => "07 · Hip-Hop / Rap / Trap — 808 Hydraulics",
            Self::SynthwaveRetro => "08 · Synthwave / Retro — Neon Laser Drive",
            Self::AcousticFolk => "09 · Acoustic / Folk — Firefly Meadow",
            Self::CinematicScore => "10 · Cinematic / Score — Constellation",
            Self::ChiptunePixel => "11 · Chiptune / 8-Bit — Pixel Sea",
            Self::GothDarkwave => "12 · Goth / Darkwave / Emo — Candle Fog",
            Self::PopDance => "13 · Pop / K-Pop / Latin — Jelly Candy",
        }
    }

    pub const fn genre_badge(self) -> &'static str {
        match self {
            Self::CalmAmbient => "Calm / Ambient",
            Self::ClassicalPiano => "Classical / Piano",
            Self::MetalHardRock => "Metal / Hard Rock",
            Self::ElectronicEdm => "Electronic / EDM",
            Self::LofiChillhop => "Lo-Fi / Chillhop",
            Self::JazzSoul => "Jazz / Soul",
            Self::HipHopTrap => "Hip-Hop / Rap / Trap",
            Self::SynthwaveRetro => "Synthwave / Retro",
            Self::AcousticFolk => "Acoustic / Folk",
            Self::CinematicScore => "Cinematic / Score",
            Self::ChiptunePixel => "Chiptune / 8-Bit",
            Self::GothDarkwave => "Goth / Darkwave",
            Self::PopDance => "Pop",
        }
    }

    /// Colour of the light around the playhead.
    pub const fn playhead_glow(self) -> Color32 {
        match self {
            Self::CalmAmbient => Color32::from_rgb(0x4A, 0xDE, 0x80),
            Self::ClassicalPiano => Color32::from_rgb(0xFB, 0xBF, 0x24),
            Self::MetalHardRock => Color32::from_rgb(0xFF, 0x6A, 0x22),
            Self::ElectronicEdm => Color32::from_rgb(0x38, 0xBD, 0xF8),
            Self::LofiChillhop => Color32::from_rgb(0x2D, 0xD4, 0xBF),
            Self::JazzSoul => Color32::from_rgb(0xFB, 0xBF, 0x24),
            Self::HipHopTrap => Color32::from_rgb(0xFF, 0x3B, 0x5C),
            Self::SynthwaveRetro => Color32::from_rgb(0x06, 0xB6, 0xD4),
            Self::AcousticFolk => Color32::from_rgb(0xFB, 0xBF, 0x24),
            Self::CinematicScore => Color32::from_rgb(0xA7, 0x8B, 0xFA),
            Self::ChiptunePixel => Color32::from_rgb(0xFF, 0x9D, 0x3C),
            Self::GothDarkwave => Color32::from_rgb(0xE8, 0x79, 0xB9),
            Self::PopDance => Color32::from_rgb(0xFF, 0x6F, 0xB5),
        }
    }

    /// Parses CLI `--demo-progress` values cleanly.
    pub fn parse_cli(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "01" | "vine" | "garden" | "calm" | "ambient" => Some(Self::CalmAmbient),
            "2" | "02" | "piano" | "classical" | "keys" => Some(Self::ClassicalPiano),
            "3" | "03" | "lava" | "metal" | "rock" | "magma" => Some(Self::MetalHardRock),
            "4" | "04" | "spark" | "electric" | "edm" | "electronic" => Some(Self::ElectronicEdm),
            "5" | "05" | "water" | "lofi" | "lo-fi" | "chillhop" => Some(Self::LofiChillhop),
            "6" | "06" | "tube" | "smoke" | "jazz" | "soul" => Some(Self::JazzSoul),
            "7" | "07" | "eq" | "808" | "bass" | "hiphop" | "hip-hop" | "rap" | "trap" => Some(Self::HipHopTrap),
            "8" | "08" | "laser" | "synthwave" | "retro" | "neon" => Some(Self::SynthwaveRetro),
            "9" | "09" | "firefly" | "meadow" | "acoustic" | "folk" => Some(Self::AcousticFolk),
            "10" | "constellation" | "stars" | "space" | "cinematic" | "score" => {
                Some(Self::CinematicScore)
            }
            "11" | "pixel" | "chiptune" | "8bit" | "8-bit" => Some(Self::ChiptunePixel),
            "12" | "goth" | "darkwave" | "emo" | "fog" => Some(Self::GothDarkwave),
            "13" | "pop" | "candy" | "jelly" | "k-pop" | "kpop" => Some(Self::PopDance),
            _ => None,
        }
    }
}

/// User preference for custom progress bar style (`Auto` classifies every song at start).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProgressBarStyle {
    #[default]
    Auto,
    Fixed(ProgressGenre),
}

impl ProgressBarStyle {
    #[allow(dead_code)]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Fixed(g) => g.short_label(),
        }
    }
}

/// Result of classifying a track at song start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassificationOutcome {
    pub genre: ProgressGenre,
    /// True when metadata gave a confident match (no early-audio override needed).
    pub confident: bool,
    /// Deterministic per-track float seed in `[0.0, 1.0)` for organic variations.
    pub seed: f32,
}

/// Weighted keyword & artist/instrument/subgenre lexicons for instant song-start classification.
const GENRE_KEYWORDS: &[(ProgressGenre, &[(&str, f32)])] = &[
    (
        ProgressGenre::CalmAmbient,
        &[
            ("ambient", 5.5),
            ("meditation", 5.0),
            ("soundscape", 5.0),
            ("chillout", 4.5),
            ("downtempo", 4.0),
            ("atmospheric", 3.5),
            ("drone", 3.5),
            ("sleep", 3.5),
            ("peaceful", 3.0),
            ("nature", 3.0),
            ("tranquil", 3.5),
            ("ethereal", 3.0),
            ("spa", 3.5),
            ("yoga", 3.5),
            ("calm", 3.5),
            ("solaris", 3.0),
            ("drift", 2.4),
            ("mist", 2.0),
            ("forest", 2.4),
            ("brian eno", 6.0),
            ("tycho", 5.0),
            ("hammock", 5.0),
            ("boards of canada", 5.0),
            ("aphex twin selected ambient", 6.0),
            ("stars of the lid", 6.0),
            ("sigur ros", 5.0),
            ("sigur rós", 5.0),
            ("bonobo", 4.0),
            ("cigarettes after sex", 4.5),
            ("khruangbin", 3.0),
            ("ólafr", 4.5),
            ("olafur arnalds", 4.5),
            ("nils frahm", 4.0),
            ("carbon based lifeforms", 5.5),
            ("helios", 4.5),
        ],
    ),
    (
        ProgressGenre::ClassicalPiano,
        &[
            ("piano", 5.5),
            ("classical", 5.5),
            ("nocturne", 5.5),
            ("sonata", 5.5),
            ("concerto", 5.5),
            ("symphony", 5.0),
            ("prelude", 5.0),
            ("etude", 5.5),
            ("étude", 5.5),
            ("waltz", 4.5),
            ("opus", 4.5),
            ("op.", 4.0),
            ("adagio", 5.0),
            ("allegro", 5.0),
            ("andante", 5.0),
            ("quartet", 4.5),
            ("violin", 4.0),
            ("cello", 4.0),
            ("harp", 3.5),
            ("claire de lune", 6.0),
            ("clair de lune", 6.0),
            ("gymnopedie", 6.0),
            ("gymnopédie", 6.0),
            ("chopin", 6.5),
            ("mozart", 6.5),
            ("beethoven", 6.5),
            ("bach", 6.0),
            ("debussy", 6.5),
            ("liszt", 6.5),
            ("rachmaninoff", 6.5),
            ("rachmaninov", 6.5),
            ("tchaikovsky", 6.0),
            ("vivaldi", 6.0),
            ("satie", 6.0),
            ("schubert", 6.0),
            ("brahms", 6.0),
            ("einaudi", 6.0),
            ("yiruma", 6.0),
            ("max richter", 5.5),
            ("joe hisaishi", 5.0),
            ("ryuichi sakamoto", 5.0),
            ("lang lang", 6.0),
            ("martha argerich", 6.0),
        ],
    ),
    (
        ProgressGenre::MetalHardRock,
        &[
            ("metal", 5.5),
            ("hard rock", 5.5),
            ("heavy metal", 6.0),
            ("thrash", 5.5),
            ("metalcore", 6.0),
            ("deathcore", 6.0),
            ("nu metal", 6.0),
            ("djent", 6.0),
            ("punk", 4.5),
            ("grunge", 4.5),
            ("rock", 3.4),
            ("overdrive", 3.5),
            ("distortion", 3.5),
            ("shred", 3.5),
            ("doom", 3.5),
            ("hell", 2.2),
            ("inferno", 3.0),
            ("metallica", 6.5),
            ("slipknot", 6.5),
            ("rammstein", 6.5),
            ("linkin park", 5.5),
            ("system of a down", 6.5),
            ("deftones", 6.0),
            ("tool", 5.0),
            ("slayer", 6.5),
            ("iron maiden", 6.5),
            ("black sabbath", 6.5),
            ("megadeth", 6.5),
            ("pantera", 6.5),
            ("korn", 6.0),
            ("disturbed", 6.0),
            ("avenged sevenfold", 6.0),
            ("bring me the horizon", 6.0),
            ("gojira", 6.5),
            ("meshuggah", 6.5),
            ("ac/dc", 6.0),
            ("nirvana", 5.5),
            ("foo fighters", 5.0),
            ("green day", 5.0),
            ("muse", 4.5),
            ("queens of the stone age", 5.5),
            ("three days grace", 5.5),
            ("breaking benjamin", 5.5),
            ("mick gordon", 6.0),
            ("riftline", 4.5),
        ],
    ),
    (
        ProgressGenre::ElectronicEdm,
        &[
            ("edm", 6.0),
            ("electronic", 5.0),
            ("techno", 5.5),
            ("house", 4.5),
            ("dubstep", 6.0),
            ("drum and bass", 6.0),
            ("drum & bass", 6.0),
            ("dnb", 5.5),
            ("trance", 5.5),
            ("electro", 5.0),
            ("hardstyle", 6.0),
            ("rave", 5.0),
            ("club mix", 5.0),
            ("remix", 3.8),
            ("vip mix", 4.5),
            ("festival", 3.5),
            ("breakbeat", 5.0),
            ("uk garage", 5.0),
            ("future bass", 5.5),
            ("psytrance", 6.0),
            ("skrillex", 6.5),
            ("deadmau5", 6.5),
            ("calvin harris", 5.5),
            ("avicii", 6.0),
            ("martin garrix", 6.0),
            ("david guetta", 5.5),
            ("tiesto", 6.0),
            ("tiësto", 6.0),
            ("armin van buuren", 6.0),
            ("daft punk", 6.0),
            ("fred again", 5.5),
            ("flume", 5.5),
            ("porter robinson", 5.5),
            ("madeon", 5.5),
            ("illenium", 6.0),
            ("odesza", 5.0),
            ("disclosure", 5.5),
            ("pendulum", 6.0),
            ("sub focus", 6.0),
            ("chase & status", 6.0),
            ("justice", 5.0),
            ("prodigy", 5.5),
            ("chemical brothers", 5.5),
            ("alan walker", 5.5),
            ("marshmello", 5.5),
            ("kygo", 5.0),
            ("zedd", 5.5),
            ("kaito", 3.8),
        ],
    ),
    (
        ProgressGenre::LofiChillhop,
        &[
            ("lo-fi", 6.5),
            ("lofi", 6.5),
            ("chillhop", 6.5),
            ("chill beats", 6.0),
            ("study beats", 6.0),
            ("beats to relax", 6.5),
            ("beats to study", 6.5),
            ("city pop", 5.0),
            ("shibuya", 4.5),
            ("rain", 2.8),
            ("coffee", 3.2),
            ("cassette", 3.8),
            ("tape", 3.0),
            ("mellow", 3.5),
            ("chill", 3.5),
            ("late night", 3.0),
            ("bedroom pop", 4.0),
            ("nujabes", 6.5),
            ("j dilla", 6.0),
            ("lofi girl", 6.5),
            ("kupla", 6.0),
            ("idealism", 6.0),
            ("tomppabeats", 6.5),
            ("eevee", 5.0),
            ("joji", 4.5),
            ("potsu", 6.0),
            ("jinsang", 6.5),
            ("sleepy fish", 6.0),
            ("haruka sato", 4.5),
            ("mireille", 3.2),
        ],
    ),
    (
        ProgressGenre::JazzSoul,
        &[
            ("jazz", 6.0),
            ("soul", 5.0),
            ("blues", 5.0),
            ("funk", 4.5),
            ("r&b", 5.0),
            ("rnb", 5.0),
            ("neo-soul", 6.0),
            ("neo soul", 6.0),
            ("bossa nova", 6.0),
            ("swing", 4.5),
            ("bebop", 6.0),
            ("saxophone", 5.5),
            ("sax", 4.5),
            ("trumpet", 4.5),
            ("motown", 5.5),
            ("lounge", 4.0),
            ("velvet", 2.8),
            ("amber", 2.4),
            ("miles davis", 6.5),
            ("john coltrane", 6.5),
            ("chet baker", 6.5),
            ("bill evans", 6.5),
            ("herbie hancock", 6.0),
            ("frank sinatra", 6.0),
            ("ella fitzgerald", 6.5),
            ("nina simone", 6.5),
            ("louis armstrong", 6.5),
            ("amy winehouse", 6.0),
            ("erykah badu", 6.0),
            ("frank ocean", 5.0),
            ("sza", 5.0),
            ("anderson .paak", 5.5),
            ("robert glasper", 6.5),
            ("kamasi washington", 6.5),
            ("laufey", 5.5),
            ("norah jones", 5.5),
            ("sade", 6.0),
            ("marvin gaye", 6.0),
            ("stevie wonder", 6.0),
            ("alicia keys", 5.0),
            ("daniel caesar", 5.5),
        ],
    ),
    (
        ProgressGenre::HipHopTrap,
        &[
            ("hip-hop", 6.0),
            ("hip hop", 6.0),
            ("rap", 5.5),
            ("trap", 5.5),
            ("808", 5.5),
            ("drill", 5.5),
            ("phonk", 6.0),
            ("boom bap", 6.0),
            ("freestyle", 4.5),
            ("cypher", 5.0),
            ("mixtape", 4.0),
            ("kendrick lamar", 6.5),
            ("drake", 5.5),
            ("travis scott", 6.5),
            ("kanye west", 6.0),
            ("ye", 2.0),
            ("playboi carti", 6.5),
            ("metro boomin", 6.5),
            ("future", 5.0),
            ("eminem", 6.5),
            ("2pac", 6.5),
            ("tupac", 6.5),
            ("notorious b.i.g", 6.5),
            ("j. cole", 6.5),
            ("tyler, the creator", 6.0),
            ("21 savage", 6.5),
            ("snoop dogg", 6.0),
            ("lil uzi vert", 6.5),
            ("lil baby", 6.5),
            ("lil wayne", 6.5),
            ("post malone", 4.5),
            ("a$ap rocky", 6.5),
            ("asap rocky", 6.5),
            ("nas", 5.0),
            ("mf doom", 6.5),
            ("outkast", 6.0),
            ("wu-tang", 6.5),
            ("gunna", 6.0),
            ("don toliver", 5.5),
            ("yeat", 6.5),
            ("central cee", 6.5),
            ("ice cube", 6.0),
            ("jay-z", 6.0),
            ("50 cent", 6.5),
            ("nf", 4.0),
            ("kordhell", 6.0),
        ],
    ),
    (
        ProgressGenre::SynthwaveRetro,
        &[
            ("synthwave", 6.5),
            ("retrowave", 6.5),
            ("outrun", 6.0),
            ("cyberpunk", 5.5),
            ("darksynth", 6.5),
            ("vaporwave", 5.5),
            ("synthpop", 5.0),
            ("synth-pop", 5.0),
            ("80s", 4.5),
            ("retro", 4.5),
            ("neon", 4.0),
            ("horizon", 3.2),
            ("midnight", 2.8),
            ("arcade", 4.0),
            ("laser", 4.0),
            ("kavinsky", 6.5),
            ("perturbator", 6.5),
            ("carpenter brut", 6.5),
            ("the midnight", 6.5),
            ("gunship", 6.5),
            ("timecop1983", 6.5),
            ("fm-84", 6.5),
            ("com truise", 6.5),
            ("m83", 5.0),
            ("chvrches", 5.0),
            ("the weeknd", 4.5),
            ("depeche mode", 5.0),
            ("new order", 5.0),
            ("a-ha", 5.0),
            ("tame impala", 4.0),
            ("nora vance", 4.8),
        ],
    ),
    (
        ProgressGenre::AcousticFolk,
        &[
            ("acoustic", 6.0),
            ("folk", 6.0),
            ("unplugged", 6.0),
            ("indie folk", 6.5),
            ("americana", 6.0),
            ("bluegrass", 6.0),
            ("country", 5.0),
            ("singer-songwriter", 5.5),
            ("guitar", 4.5),
            ("campfire", 5.0),
            ("ballad", 4.0),
            ("fingerstyle", 5.5),
            ("bon iver", 6.5),
            ("fleet foxes", 6.5),
            ("phoebe bridgers", 6.0),
            ("elliott smith", 6.5),
            ("sufjan stevens", 6.0),
            ("iron & wine", 6.5),
            ("noah kahan", 6.0),
            ("hozier", 5.5),
            ("the lumineers", 6.5),
            ("mumford & sons", 6.5),
            ("vance joy", 6.0),
            ("ben howard", 6.0),
            ("nick drake", 6.5),
            ("bob dylan", 6.0),
            ("johnny cash", 5.5),
            ("zach bryan", 6.0),
            ("chris stapleton", 5.5),
            ("lord huron", 5.5),
            ("gregory alan isakov", 6.5),
            ("passenger", 5.5),
            ("james bay", 5.0),
            ("ed sheeran", 4.5),
            ("kieran & the echoes", 4.0),
        ],
    ),
    (
        ProgressGenre::CinematicScore,
        &[
            ("soundtrack", 6.0),
            ("ost", 5.5),
            ("original score", 6.5),
            ("film score", 6.5),
            ("score", 4.5),
            ("orchestral", 5.5),
            ("orchestra", 5.0),
            ("cinematic", 6.0),
            ("epic", 4.5),
            ("main title", 5.5),
            ("main theme", 5.5),
            ("overture", 5.5),
            ("finale", 4.5),
            ("suite", 4.5),
            ("starlight", 3.6),
            ("interstellar", 6.0),
            ("inception", 5.5),
            ("dune", 5.0),
            ("hans zimmer", 6.5),
            ("john williams", 6.5),
            ("ludwig göransson", 6.5),
            ("ludwig goransson", 6.5),
            ("howard shore", 6.5),
            ("ramin djawadi", 6.5),
            ("two steps from hell", 6.5),
            ("thomas bergersen", 6.5),
            ("ennio morricone", 6.5),
            ("james horner", 6.5),
            ("alan silvestri", 6.5),
            ("jeremy soule", 6.5),
            ("bear mccreary", 6.5),
            ("hiroyuki sawano", 6.5),
            ("yuki hayashi", 6.0),
            ("nobuo uematsu", 6.5),
            ("yoko shimomura", 6.5),
            ("gareth coker", 6.5),
            ("austin wintory", 6.5),
            ("gustavo santaolalla", 5.5),
            ("kevin penkin", 6.5),
        ],
    ),
    (
        ProgressGenre::ChiptunePixel,
        &[
            ("chiptune", 7.0),
            ("chip tune", 7.0),
            ("8-bit", 6.5),
            ("8 bit", 6.5),
            ("8bit", 6.5),
            ("16-bit", 6.0),
            ("bitpop", 6.5),
            ("nintendocore", 6.5),
            ("game boy", 6.0),
            ("gameboy", 6.0),
            ("commodore 64", 6.0),
            ("pixel", 3.2),
            ("anamanaguchi", 7.0),
            ("chipzel", 7.0),
            ("sabrepulse", 7.0),
            ("disasterpeace", 6.5),
            ("koji kondo", 6.5),
            ("super mario", 5.5),
            ("tetris", 5.0),
            ("undertale", 5.5),
            ("shovel knight", 6.5),
        ],
    ),
    (
        ProgressGenre::GothDarkwave,
        &[
            ("darkwave", 7.0),
            ("dark wave", 7.0),
            ("coldwave", 7.0),
            ("goth", 6.0),
            ("gothic", 5.5),
            ("deathrock", 6.5),
            ("post-punk", 6.5),
            ("post punk", 6.5),
            ("witch house", 6.5),
            ("dreampunk", 5.0),
            ("emo", 5.0),
            ("graveyard", 3.2),
            ("vampire", 2.8),
            ("the cure", 6.5),
            ("joy division", 6.5),
            ("bauhaus", 6.0),
            ("siouxsie", 6.5),
            ("sisters of mercy", 6.5),
            ("molchat doma", 7.0),
            ("молчат дома", 7.0),
            ("lebanon hanover", 7.0),
            ("boy harsher", 7.0),
            ("she past away", 7.0),
            ("twin tribes", 7.0),
            ("drab majesty", 7.0),
            ("type o negative", 6.0),
            ("my chemical romance", 6.0),
            ("lil peep", 6.5),
            ("ghostemane", 6.0),
            ("crystal castles", 6.0),
            ("буерак", 6.5),
            ("ploho", 6.5),
        ],
    ),
    (
        ProgressGenre::PopDance,
        &[
            ("k-pop", 6.5),
            ("kpop", 6.5),
            ("j-pop", 5.5),
            ("dance pop", 6.0),
            ("dance-pop", 6.0),
            ("hyperpop", 6.0),
            ("teen pop", 6.0),
            ("pop", 3.2),
            ("reggaeton", 6.0),
            ("latin pop", 6.0),
            ("bubblegum", 5.0),
            ("eurovision", 5.0),
            ("taylor swift", 6.0),
            ("ariana grande", 6.0),
            ("dua lipa", 6.0),
            ("olivia rodrigo", 5.5),
            ("sabrina carpenter", 6.5),
            ("chappell roan", 6.0),
            ("charli xcx", 6.0),
            ("katy perry", 6.5),
            ("lady gaga", 6.0),
            ("britney spears", 6.5),
            ("justin bieber", 6.0),
            ("harry styles", 5.5),
            ("miley cyrus", 5.5),
            ("rihanna", 5.0),
            ("bruno mars", 5.0),
            ("doja cat", 5.0),
            ("shakira", 6.0),
            ("bad bunny", 6.0),
            ("karol g", 6.0),
            ("bts", 6.0),
            ("blackpink", 6.5),
            ("newjeans", 6.5),
            ("twice", 4.0),
            ("ive", 2.4),
            ("abba", 6.0),
        ],
    ),
];

/// Fast deterministic hash for track seeds & varied fallback distribution.
fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Checks for whole-word or clean substring match to avoid spurious partial hits
/// (e.g. `"rap"` inside `"trapeze"` or `"ye"` inside `"eyes"`).
fn contains_term(haystack: &str, needle: &str) -> bool {
    if needle.len() >= 5 || needle.contains(' ') {
        return haystack.contains(needle);
    }
    let bytes = haystack.as_bytes();
    let nbytes = needle.as_bytes();
    let mut start = 0usize;
    while let Some(rel) = haystack[start..].find(needle) {
        let idx = start + rel;
        let end = idx + nbytes.len();
        let left_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric();
        let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

/// Classifies a track immediately at song start using track title, artists, album,
/// optional originating context (playlist/mood title), and passively cached YouTube `/player` hints.
pub fn classify_track(
    track: &Track,
    context_hint: Option<&str>,
    meta_hints: Option<&TrackMetaHints>,
) -> ClassificationOutcome {
    let title_l = track.title.to_lowercase();
    let artists_l = track.artists.join(" ").to_lowercase();
    let album_l = track
        .album
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();
    let ctx_l = context_hint.unwrap_or_default().to_lowercase();

    let (kw_l, desc_l) = if let Some(h) = meta_hints {
        (
            h.keywords.join(" ").to_lowercase(),
            h.short_description
                .as_deref()
                .unwrap_or_default()
                .to_lowercase(),
        )
    } else {
        (String::new(), String::new())
    };

    let mut scores = [0.0_f32; ProgressGenre::ALL.len()];

    for &(genre, terms) in GENRE_KEYWORDS {
        let gi = genre.index();
        for &(term, weight) in terms {
            if contains_term(&artists_l, term) {
                scores[gi] += weight * 1.35;
            }
            if contains_term(&title_l, term) {
                scores[gi] += weight * 1.15;
            }
            if !album_l.is_empty() && contains_term(&album_l, term) {
                scores[gi] += weight * 0.85;
            }
            if !kw_l.is_empty() && contains_term(&kw_l, term) {
                scores[gi] += weight * 0.90;
            }
            if !ctx_l.is_empty() && contains_term(&ctx_l, term) {
                scores[gi] += weight * 0.70;
            }
            if !desc_l.is_empty() && contains_term(&desc_l, term) {
                scores[gi] += weight * 0.45;
            }
        }
    }

    // Subtle structural heuristics:
    // - Featuring credits ("feat.", "ft.") often skew toward Hip-Hop/Trap or EDM.
    if title_l.contains("feat.") || title_l.contains("(ft.") || title_l.contains(" ft ") {
        scores[ProgressGenre::HipHopTrap.index()] += 1.4;
        scores[ProgressGenre::ElectronicEdm.index()] += 0.9;
    }
    // - Long compositions (> 6 min) skew slightly toward Classical, Ambient, or Cinematic Score.
    if let Some(secs) = track.duration_secs {
        if secs >= 360 {
            scores[ProgressGenre::ClassicalPiano.index()] += 0.9;
            scores[ProgressGenre::CalmAmbient.index()] += 0.8;
            scores[ProgressGenre::CinematicScore.index()] += 0.8;
        } else if secs <= 155 {
            scores[ProgressGenre::LofiChillhop.index()] += 0.6;
            scores[ProgressGenre::HipHopTrap.index()] += 0.5;
        }
    }

    let seed_hash = hash_str(&format!("{}:{}", track.video_id, track.title));
    let seed = ((seed_hash & 0x00FF_FFFF) as f32) / (0x0100_0000 as f32);

    let mut best_idx = 0usize;
    let mut best_score = -1.0_f32;
    for (i, &s) in scores.iter().enumerate() {
        if s > best_score {
            best_score = s;
            best_idx = i;
        }
    }

    if best_score >= 2.2 {
        ClassificationOutcome {
            genre: ProgressGenre::from_index(best_idx),
            confident: best_score >= 4.2,
            seed,
        }
    } else {
        // Ambiguous metadata: start with a varied but deterministic style, so unknown tracks do not
        // all look the same, and let the first seconds of audio decide.
        let general: Vec<ProgressGenre> = ProgressGenre::ALL.iter().copied().filter(|g| g.suits_unknown_songs()).collect();
        ClassificationOutcome {
            genre: general[(seed_hash as usize) % general.len()],
            confident: false,
            seed,
        }
    }
}

/// Accumulated real-time audio features collected during the first ~2.5s of an unconfident track
/// so songs with minimal/opaque metadata still receive an acoustically matched progress style.
#[derive(Debug, Clone, Default)]
pub struct EarlyAudioAccumulator {
    pub samples: u32,
    pub sum_rms: f32,
    pub sum_bass: f32,
    pub sum_mid: f32,
    pub sum_high: f32,
    pub sum_centroid: f32,
    pub sum_onset: f32,
    pub sum_zcr: f32,
    pub sum_heat: f32,
    pub beat_count: u32,
    pub last_beat_seq: u32,
    pub elapsed_secs: f32,
}

impl EarlyAudioAccumulator {
    pub fn reset(&mut self, current_beat_seq: u32) {
        *self = Self {
            last_beat_seq: current_beat_seq,
            ..Self::default()
        };
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &mut self,
        dt: f32,
        rms: f32,
        bass: f32,
        mid: f32,
        high: f32,
        centroid: f32,
        onset: f32,
        zcr: f32,
        heat: f32,
        beat_seq: u32,
    ) {
        if rms < 0.015 {
            return;
        }
        self.samples += 1;
        self.elapsed_secs += dt;
        self.sum_rms += rms;
        self.sum_bass += bass;
        self.sum_mid += mid;
        self.sum_high += high;
        self.sum_centroid += centroid;
        self.sum_onset += onset;
        self.sum_zcr += zcr;
        self.sum_heat += heat;
        if beat_seq != self.last_beat_seq {
            self.beat_count += beat_seq.wrapping_sub(self.last_beat_seq).min(3);
            self.last_beat_seq = beat_seq;
        }
    }

    /// Ready to refine once we have ~2.4 seconds of audible playback.
    pub fn is_ready(&self) -> bool {
        self.elapsed_secs >= 2.4 && self.samples >= 40
    }

    /// Picks the closest matching genre concept from the averaged early-song audio profile.
    pub fn classify_audio(&self, seed: f32) -> ProgressGenre {
        let n = self.samples.max(1) as f32;
        let rms = self.sum_rms / n;
        let bass = self.sum_bass / n;
        let mid = self.sum_mid / n;
        let high = self.sum_high / n;
        let centroid = self.sum_centroid / n;
        let onset = self.sum_onset / n;
        let zcr = self.sum_zcr / n;
        let beats_per_sec = self.beat_count as f32 / self.elapsed_secs.max(0.5);

        // Heavy distorted / aggressive high-energy wall of sound -> Metal / Hard Rock
        if rms > 0.56 && zcr > 0.34 && high > 0.42 && bass > 0.45 {
            return ProgressGenre::MetalHardRock;
        }
        // Punchy sub-bass dominant with crisp transient drops -> Hip-Hop / Trap
        if bass > mid * 1.24 && bass > 0.48 && onset > 0.22 {
            return ProgressGenre::HipHopTrap;
        }
        // Fast driving tempo + bright high-frequency energy -> Electronic / EDM or Synthwave
        if beats_per_sec >= 1.95 && (high > 0.36 || centroid > 0.46) {
            return if centroid > 0.54 {
                ProgressGenre::ElectronicEdm
            } else {
                ProgressGenre::SynthwaveRetro
            };
        }
        // Very gentle, low transient density, smooth sustained energy -> Calm / Ambient or Cinematic
        if onset < 0.13 && beats_per_sec < 0.9 {
            return if mid > bass * 1.15 && rms > 0.28 {
                ProgressGenre::CinematicScore
            } else {
                ProgressGenre::CalmAmbient
            };
        }
        // Warm mid-heavy, low zcr, smooth mellow groove -> Jazz / Soul or Lo-Fi or Classical/Acoustic
        if centroid < 0.36 && zcr < 0.22 {
            return if bass > 0.38 {
                ProgressGenre::LofiChillhop
            } else if onset > 0.18 {
                ProgressGenre::ClassicalPiano
            } else {
                ProgressGenre::JazzSoul
            };
        }
        if mid > bass && zcr < 0.30 {
            return if seed < 0.5 {
                ProgressGenre::AcousticFolk
            } else {
                ProgressGenre::JazzSoul
            };
        }

        // A steady beat with everything in balance is most likely pop.
        if beats_per_sec >= 1.2 { ProgressGenre::PopDance } else { ProgressGenre::SynthwaveRetro }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_track(title: &str, artist: &str, album: Option<&str>) -> Track {
        Track {
            video_id: format!("vid_{title}"),
            title: title.to_owned(),
            artists: vec![artist.to_owned()],
            album: album.map(str::to_owned),
            duration_secs: Some(215),
            ..Track::default()
        }
    }

    #[test]
    fn classifies_every_genre_from_metadata() {
        let cases = [
            (
                mk_track("Deep Forest Drift", "Brian Eno", Some("Ambient 1")),
                ProgressGenre::CalmAmbient,
            ),
            (
                mk_track("Nocturne Op. 9 No. 2", "Frédéric Chopin", Some("Piano Works")),
                ProgressGenre::ClassicalPiano,
            ),
            (
                mk_track("Master of Puppets", "Metallica", Some("Thrash Metal")),
                ProgressGenre::MetalHardRock,
            ),
            (
                mk_track("Strobe (Club Mix)", "deadmau5", Some("Electronic Anthems")),
                ProgressGenre::ElectronicEdm,
            ),
            (
                mk_track("Shibuya Rain", "Nujabes", Some("Lo-Fi Study Beats")),
                ProgressGenre::LofiChillhop,
            ),
            (
                mk_track("Blue in Green", "Miles Davis", Some("Kind of Blue")),
                ProgressGenre::JazzSoul,
            ),
            (
                mk_track("HUMBLE.", "Kendrick Lamar", Some("DAMN.")),
                ProgressGenre::HipHopTrap,
            ),
            (
                mk_track("Nightcall", "Kavinsky", Some("OutRun")),
                ProgressGenre::SynthwaveRetro,
            ),
            (
                mk_track("Holocene (Acoustic)", "Bon Iver", Some("Indie Folk")),
                ProgressGenre::AcousticFolk,
            ),
            (
                mk_track("Time (Main Theme)", "Hans Zimmer", Some("Inception OST")),
                ProgressGenre::CinematicScore,
            ),
            (
                mk_track("Endless Fantasy", "Anamanaguchi", Some("8-bit Anthems")),
                ProgressGenre::ChiptunePixel,
            ),
            (
                mk_track("Sudno", "Molchat Doma", Some("Etazhi")),
                ProgressGenre::GothDarkwave,
            ),
            (
                mk_track("Levitating", "Dua Lipa", Some("Future Nostalgia")),
                ProgressGenre::PopDance,
            ),
        ];
        assert_eq!(cases.len(), ProgressGenre::ALL.len());

        for (track, expected) in cases {
            let out = classify_track(&track, None, None);
            assert_eq!(
                out.genre, expected,
                "track '{}' by {:?} misclassified as {:?}",
                track.title, track.artists, out.genre
            );
            assert!(out.confident);
        }
    }

    #[test]
    fn unknown_songs_never_start_as_pixel_art_or_graveyard() {
        for i in 0..400 {
            let out = classify_track(&mk_track(&format!("Xyz {i}"), "Qrst", None), None, None);
            assert!(!out.confident && out.genre.suits_unknown_songs(), "{:?}", out.genre);
        }
    }

    #[test]
    fn every_style_has_its_own_index_and_command_line_name() {
        for (i, g) in ProgressGenre::ALL.iter().enumerate() {
            assert_eq!(g.index(), i);
            assert_eq!(ProgressGenre::parse_cli(&(i + 1).to_string()), Some(*g));
            assert!(g.display_name().starts_with(&format!("{:02} · ", i + 1)));
        }
    }

    #[test]
    fn uses_youtube_player_meta_hints_when_title_is_opaque() {
        let track = mk_track("Track 04", "Unknown Artist", None);
        let hints = TrackMetaHints {
            keywords: vec!["heavy metal".into(), "thrash".into(), "guitar riff".into()],
            category: Some("Music".into()),
            short_description: None,
        };
        let out = classify_track(&track, None, Some(&hints));
        assert_eq!(out.genre, ProgressGenre::MetalHardRock);
        assert!(out.confident);
    }
}
