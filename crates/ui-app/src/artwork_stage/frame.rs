//! Per-frame data handed from the simulation to the GPU renderer. Buffers are reused every frame.

/// Number of `vec4` slots in the global uniform block (see `shaders/common.glsl`).
pub const GLOBALS: usize = 48;
/// Bones per skinned character.
pub const BONES: usize = 24;
/// Texels per character row in the bone texture: 3 per bone plus 3 of per-character data.
pub const BONE_TEXELS: usize = BONES * 3 + 3;
pub const MAX_CHARS: usize = 64;

/// Skinned meshes; the discriminant indexes the GPU mesh table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Skin {
    HeroMale,
    HeroFemale,
    FanMale,
    FanFemale,
    Titan,
}

/// Rigid instanced meshes; the discriminant indexes the GPU mesh table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Prop {
    HexColumn,
    Boulder,
    FlyingV,
    Mic,
    DrumKit,
    Cymbal,
}
pub const PROP_COUNT: usize = 6;

#[derive(Clone, Copy, Debug)]
pub struct SkinDraw {
    pub mesh: Skin,
    pub first: u32,
    pub count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RibbonVert {
    pub p: [f32; 3],
    /// Tangent for hair, normal for membranes; `w` selects: 0 = hair, 1 = membrane, 2 = glow.
    pub t: [f32; 4],
    /// rgb colour, a = across-ribbon coordinate in `[-1, 1]`.
    pub c: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CapsuleInst {
    pub a: [f32; 4],
    pub b: [f32; 4],
    /// rgb albedo (or emission when `w < 0`), `w` = specular strength.
    pub c: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PropInst {
    /// Three rows of an affine matrix.
    pub m: [[f32; 4]; 3],
    pub tint: [f32; 4],
}

/// Particle look, decoded in `particle.frag` (3 = ash flakes, emitted by `ember.vert` only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fx {
    /// Additive glowing droplet, stretched along its velocity.
    Spark = 0,
    /// Additive licking flame sprite.
    Flame = 1,
    /// Alpha-blended lit smoke puff.
    Smoke = 2,
    /// Additive soft glow.
    Glow = 4,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleInst {
    /// xyz + radius (metres).
    pub p: [f32; 4],
    /// Streak vector (metres) + `Fx` kind.
    pub s: [f32; 4],
    /// rgb (HDR) + opacity.
    pub c: [f32; 4],
    /// normalized age, random, rotation, unused.
    pub e: [f32; 4],
}

#[derive(Default)]
pub struct FrameData {
    pub globals: Vec<[f32; 4]>,
    pub bones: Vec<[f32; 4]>,
    pub skins: Vec<SkinDraw>,
    pub props: [Vec<PropInst>; PROP_COUNT],
    pub capsules: Vec<CapsuleInst>,
    /// Opaque hair and membranes (triangle list).
    pub ribbons: Vec<RibbonVert>,
    /// Additive ribbons such as lightning (triangle list).
    pub glow: Vec<RibbonVert>,
    pub particles: Vec<ParticleInst>,
    /// GPU-animated embers and lava-fountain droplets (counts only).
    pub embers: u32,
    pub fountain: u32,
    /// Incremented whenever the simulation advances, so paused repaints can reuse the last image.
    pub serial: u64,
    pub quality: Quality,
}

impl FrameData {
    pub fn clear(&mut self) {
        self.globals.clear();
        self.globals.resize(GLOBALS, [0.0; 4]);
        self.bones.clear();
        self.skins.clear();
        self.props.iter_mut().for_each(Vec::clear);
        self.capsules.clear();
        self.ribbons.clear();
        self.glow.clear();
        self.particles.clear();
    }
}

/// Rendering budget, chosen from the user's reactive-level setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// GPU time target per frame in milliseconds.
    pub budget_ms: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    /// Upper bound of internal lines rendered, independent of the window size.
    pub max_lines: f32,
    pub samples: i32,
    /// Number of simulated people in the crowd.
    pub crowd: usize,
}

impl Quality {
    pub const EFFICIENT: Self = Self {
        budget_ms: 5.0,
        min_scale: 0.35,
        max_scale: 0.6,
        max_lines: 540.0,
        samples: 2,
        crowd: 16,
    };
    pub const BALANCED: Self = Self {
        budget_ms: 9.0,
        min_scale: 0.45,
        max_scale: 0.85,
        max_lines: 900.0,
        samples: 4,
        crowd: 30,
    };
    pub const BEAUTIFUL: Self = Self {
        budget_ms: 12.5,
        min_scale: 0.55,
        max_scale: 1.0,
        max_lines: 1440.0,
        samples: 4,
        crowd: 46,
    };
}

impl Default for Quality {
    fn default() -> Self {
        Self::BALANCED
    }
}
