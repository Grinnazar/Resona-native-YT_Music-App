//! What was built in Blender: places with their baked light, and creatures with bones and movements.
//! The files are written by the scripts in `tools/neon-art`.

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};

use serde::Deserialize;

use super::film::GROUPS;
use super::signs::{self, Signs};
use super::space::{v3, Place, Quat, V3};

/// Size of one corner in every file.
pub const CORNER: usize = 32;

/// Unpacks a file: a description and the numbers it talks about.
fn unpack<T: for<'a> Deserialize<'a>>(file: &[u8]) -> Result<(T, Vec<u8>), String> {
    let packed = file.strip_prefix(b"NEO1").ok_or("not a neon file")?;
    let mut raw = Vec::with_capacity(packed.len() * 3);
    flate2::read::ZlibDecoder::new(packed).read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let len = raw.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("empty")?;
    let info = serde_json::from_slice(raw.get(4..4 + len).ok_or("cut off")?).map_err(|e| e.to_string())?;
    raw.drain(..4 + len);
    Ok((info, raw))
}

fn piece(raw: &[u8], at: usize, len: usize) -> Result<Vec<u8>, String> {
    raw.get(at..at + len).map(<[u8]>::to_vec).ok_or_else(|| "cut off".into())
}

/// Corners and triangles for the graphics card.
pub struct Mesh {
    pub lo: V3,
    pub hi: V3,
    pub corners: Vec<u8>,
    pub triangles: Vec<u8>,
    pub count: usize,
    /// Numbers of corners take four bytes instead of two.
    pub wide: bool,
}

/// A lit thing in a place.
#[derive(Debug, Clone, Deserialize)]
pub struct Lamp {
    pub at: [f32; 3],
    /// From its middle to its end.
    pub half: [f32; 3],
    pub wide: f32,
    pub group: usize,
    pub aux: usize,
    pub rgb: [f32; 3],
    pub flux: f32,
    /// The way it shines.
    pub face: [f32; 3],
}

#[derive(Deserialize)]
struct StageInfo {
    lo: [f32; 3],
    hi: [f32; 3],
    scale: [f32; GROUPS],
    side: usize,
    marks: HashMap<String, Vec<Vec<f32>>>,
    lamps: Vec<Lamp>,
    verts: usize,
    tris: usize,
    /// Triangles before the glass begins.
    solid: usize,
    #[serde(default)]
    probes: usize,
    #[serde(default)]
    probe_at: usize,
    at: usize,
    idx: usize,
}

/// A place whose light was baked, lamp group by lamp group.
pub struct Stage {
    pub mesh: Mesh,
    pub solid: usize,
    /// Brightest baked value of every group.
    pub scale: [f32; GROUPS],
    pub side: usize,
    /// Two pictures with four groups each; a third one has the morning sun at three heights.
    pub light: Vec<u8>,
    pub lamps: Vec<Lamp>,
    marks: HashMap<String, Vec<Vec<f32>>>,
    /// Light from six sides at the points of a grid.
    probes: Vec<u8>,
}

impl Stage {
    pub fn read(file: &[u8], light: &[u8]) -> Result<Self, String> {
        let (info, raw): (StageInfo, _) = unpack(file)?;
        let sheet = image::load_from_memory(light).map_err(|e| e.to_string())?.into_luma8();
        let side = info.side;
        let layers = sheet.height() as usize / side.max(1);
        if sheet.width() as usize != side * 4 || sheet.height() as usize != side * layers || !(2..=3).contains(&layers) {
            return Err("light has the wrong size".into());
        }
        let px = sheet.as_raw();
        let mut out = vec![0; side * side * 4 * layers];
        for (i, v) in out.iter_mut().enumerate() {
            let (layer, g, y, x) = (i / (side * side * 4), i % 4, (i / 4 / side) % side, (i / 4) % side);
            *v = px[(layer * side + y) * side * 4 + g * side + x];
        }
        Ok(Self {
            mesh: Mesh {
                lo: info.lo.into(),
                hi: info.hi.into(),
                corners: piece(&raw, info.at, info.verts * CORNER)?,
                triangles: piece(&raw, info.idx, info.tris * 12)?,
                count: info.tris * 3,
                wide: true,
            },
            solid: info.solid * 3,
            scale: info.scale,
            side,
            light: out,
            probes: piece(&raw, info.probe_at, info.probes * 6 * GROUPS)?,
            lamps: info.lamps,
            marks: info.marks,
        })
    }

    /// Places with a name; the same name may be given more than once.
    pub fn marks(&self, name: &str) -> impl Iterator<Item = V3> + '_ {
        self.marks.get(name).into_iter().flatten().map(|m| v3(m[0], m[1], m[2]))
    }

    pub fn mark(&self, name: &str) -> V3 {
        self.marks(name).next().unwrap_or_default()
    }

    /// Light from right, left, back, front, above and below for somebody who stands there.
    pub fn light_at(&self, p: V3, lamps: &[[f32; 4]; GROUPS]) -> [[f32; 3]; 6] {
        let mut out = [[0.0; 3]; 6];
        let mut start = 0;
        let boxes = self.marks.get("probe_box").into_iter().flatten().filter(|b| b.len() >= 9);
        // The first box that has the point inside, or the last one.
        let mut best: Option<(usize, &Vec<f32>, bool)> = None;
        for b in boxes {
            let n = [b[6] as usize, b[7] as usize, b[8] as usize];
            let inside = (0..3).all(|i| [p.x, p.y, p.z][i] >= b[i] - 0.4 && [p.x, p.y, p.z][i] <= b[i + 3] + 0.4);
            if best.is_none_or(|(_, _, i)| !i) {
                best = Some((start, b, inside));
            }
            start += n[0] * n[1] * n[2];
        }
        let Some((start, b, _)) = best else { return out };
        let n = [b[6] as usize, b[7] as usize, b[8] as usize];
        let at: [f32; 3] = std::array::from_fn(|i| {
            let k = ([p.x, p.y, p.z][i] - b[i]) / (b[i + 3] - b[i]).max(1e-3);
            k.clamp(0.0, 1.0) * (n[i] - 1) as f32
        });
        for corner in 0..8 {
            let pick: [usize; 3] = std::array::from_fn(|i| ((at[i] as usize) + (corner >> i & 1)).min(n[i] - 1));
            let w: f32 = (0..3).map(|i| if corner >> i & 1 == 1 { at[i].fract() } else { 1.0 - at[i].fract() }).product();
            let probe = start + (pick[2] * n[1] + pick[1]) * n[0] + pick[0];
            for (side, o) in out.iter_mut().enumerate() {
                let Some(v) = self.probes.get((probe * 6 + side) * GROUPS..(probe * 6 + side + 1) * GROUPS) else { continue };
                for (g, v) in v.iter().enumerate() {
                    let e = f32::from(*v) / 255.0;
                    let e = e * e * e * self.scale[g] * w;
                    for c in 0..3 {
                        o[c] += e * lamps[g][c];
                    }
                }
            }
        }
        out
    }
}

/// Place of a bone against its parent.
#[derive(Debug, Clone, Copy)]
pub struct Bend {
    pub q: Quat,
    pub t: V3,
    pub s: V3,
}

pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
}

pub struct Clip {
    pub name: String,
    pub frames: usize,
    pub again: bool,
    pub marks: HashMap<String, f32>,
    /// Metres per second the feet expect.
    pub speed: f32,
    span: f32,
    data: Vec<i16>,
}

/// Movements are kept in this many pictures per second.
pub const FPS: f32 = 30.0;

impl Clip {
    pub fn secs(&self) -> f32 {
        (self.frames.max(2) - 1) as f32 / FPS
    }

    fn bend(&self, bone: usize, t: f32) -> Bend {
        let last = (self.frames - 1) as f32;
        let f = t * FPS;
        let f = if self.again && last > 0.0 { f.rem_euclid(last) } else { f.clamp(0.0, last) };
        let (i, k) = (f as usize, f.fract());
        let j = (i + 1).min(self.frames - 1);
        let v = |n: usize| {
            let row = (bone * 10 + n) * self.frames;
            (f32::from(self.data[row + i]), f32::from(self.data[row + j]))
        };
        let mix = |n: usize, scale: f32| {
            let (a, b) = v(n);
            (a + (b - a) * k) * scale
        };
        let q = Quat(std::array::from_fn(|n| mix(n, 1.0 / 32767.0))).unit();
        let t = self.span / 32767.0;
        Bend { q, t: v3(mix(4, t), mix(5, t), mix(6, t)), s: v3(mix(7, 1.0 / 8192.0), mix(8, 1.0 / 8192.0), mix(9, 1.0 / 8192.0)) }
    }
}

#[derive(Deserialize)]
struct BoneInfo {
    name: String,
    parent: i32,
    bind: [f32; 12],
    rest: [f32; 10],
}

#[derive(Deserialize)]
struct ClipInfo {
    name: String,
    frames: usize,
    span: f32,
    at: usize,
    #[serde(rename = "loop")]
    again: bool,
    #[serde(default)]
    marks: HashMap<String, f32>,
    #[serde(default)]
    speed: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Part {
    pub surface: String,
    pub first: usize,
    pub count: usize,
}

impl Part {
    /// Lets light through and is drawn after everything else.
    pub fn clear(&self) -> bool {
        matches!(self.surface.as_str(), "glass" | "wire")
    }
}

#[derive(Deserialize)]
struct ModelInfo {
    lo: [f32; 3],
    hi: [f32; 3],
    uv: [f32; 4],
    #[serde(default)]
    bones: Vec<BoneInfo>,
    #[serde(default)]
    clips: Vec<ClipInfo>,
    verts: usize,
    tris: usize,
    at: usize,
    idx: usize,
    wide: bool,
    parts: Vec<Part>,
}

/// Somebody, or a thing that moves as a whole.
pub struct Model {
    pub mesh: Mesh,
    pub uv: [f32; 4],
    pub parts: Vec<Part>,
    pub bones: Vec<Bone>,
    /// From the body at rest into each bone.
    pub binds: Vec<Place>,
    rest: Vec<Bend>,
    pub clips: Vec<Clip>,
}

impl Model {
    pub fn read(file: &[u8]) -> Result<Self, String> {
        let (info, raw): (ModelInfo, _) = unpack(file)?;
        let bend = |r: &[f32; 10]| Bend { q: Quat([r[0], r[1], r[2], r[3]]), t: v3(r[4], r[5], r[6]), s: v3(r[7], r[8], r[9]) };
        let mut clips = Vec::new();
        for c in info.clips {
            let bytes = piece(&raw, c.at, info.bones.len() * 10 * c.frames * 2)?;
            let data = bytes.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
            clips.push(Clip { name: c.name, frames: c.frames.max(1), again: c.again, marks: c.marks, speed: c.speed, span: c.span, data });
        }
        let mut model = Self {
            mesh: Mesh {
                lo: info.lo.into(),
                hi: info.hi.into(),
                corners: piece(&raw, info.at, info.verts * CORNER)?,
                triangles: piece(&raw, info.idx, info.tris * 3 * if info.wide { 4 } else { 2 })?,
                count: info.tris * 3,
                wide: info.wide,
            },
            uv: info.uv,
            parts: info.parts,
            binds: info.bones.iter().map(|b| Place(std::array::from_fn(|r| std::array::from_fn(|c| b.bind[r * 4 + c])))).collect(),
            rest: info.bones.iter().map(|b| bend(&b.rest)).collect(),
            bones: info.bones.into_iter().map(|b| Bone { name: b.name, parent: usize::try_from(b.parent).ok() }).collect(),
            clips,
        };
        if model.bones.is_empty() {
            // A thing without bones hangs on one that does not move.
            model.bones.push(Bone { name: "root".into(), parent: None });
            model.binds.push(Place::default());
            model.rest.push(Bend { q: Quat::default(), t: V3::default(), s: v3(1.0, 1.0, 1.0) });
        }
        Ok(model)
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }

    pub fn clip(&self, name: &str) -> usize {
        self.clips.iter().position(|c| c.name == name).unwrap_or(0)
    }

    /// The pose of a movement after `t` seconds.
    pub fn pose(&self, clip: usize, t: f32) -> Pose {
        match self.clips.get(clip) {
            Some(c) => Pose((0..self.bones.len()).map(|b| c.bend(b, t)).collect()),
            None => Pose(self.rest.clone()),
        }
    }
}

/// How somebody holds every bone. Can be bent further before it is drawn.
#[derive(Clone)]
pub struct Pose(pub Vec<Bend>);

impl Pose {
    pub fn blend(&mut self, o: &Pose, k: f32) {
        for (a, b) in self.0.iter_mut().zip(&o.0) {
            *a = Bend { q: a.q.blend(b.q, k), t: a.t.lerp(b.t, k), s: a.s.lerp(b.s, k) };
        }
    }

    /// Turns a bone in its own frame.
    pub fn bend(&mut self, bone: Option<usize>, q: Quat) {
        if let Some(b) = bone.and_then(|b| self.0.get_mut(b)) {
            b.q = b.q * q;
        }
    }

    /// Every bone in the room of the body. `turns` twist single bones, and all that hangs on them,
    /// in that room.
    pub fn stand(&self, model: &Model, turns: &[(Option<usize>, Quat)]) -> Vec<Place> {
        let mut out: Vec<Place> = Vec::with_capacity(self.0.len());
        for (i, (b, bone)) in self.0.iter().zip(&model.bones).enumerate() {
            let own = Place::stretched(b.t, b.q, b.s);
            let mut at = match bone.parent {
                Some(p) if p < out.len() => out[p] * own,
                _ => own,
            };
            for (_, q) in turns.iter().filter(|t| t.0 == Some(i)) {
                let mid = at.point(V3::default());
                at = Place::new(mid, *q, 1.0) * Place::new(-mid, Quat::default(), 1.0) * at;
            }
            out.push(at);
        }
        out
    }
}

macro_rules! art {
    ($($name:ident: $file:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Who { $($name),* }
        impl Who {
            fn file(self) -> &'static [u8] {
                match self { $(Who::$name => include_bytes!(concat!("../../../../../assets/neon/", $file, ".nm"))),* }
            }
            #[cfg(test)]
            pub const ALL: &'static [Who] = &[$(Who::$name),*];
        }
    };
}

macro_rules! places {
    ($($name:ident: $file:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Set { $($name),* }
        impl Set {
            fn files(self) -> [&'static [u8]; 2] {
                match self { $(Set::$name => [
                    include_bytes!(concat!("../../../../../assets/neon/", $file, ".set")),
                    include_bytes!(concat!("../../../../../assets/neon/", $file, ".light.webp")),
                ]),* }
            }
            #[cfg(test)]
            pub const ALL: &'static [Set] = &[$(Set::$name),*];
        }
    };
}

art! {
    Cat: "cat",
    Speaker: "speaker",
    Car: "car",
    Cab: "cab",
    Van: "van",
    Drone: "drone",
    Whale: "whale",
    Manta: "manta",
    Jelly: "jelly",
    Walker: "walker",
    Strap: "strap",
    Can: "can",
    Swallow: "swallow",
}

places! {
    Street: "street",
    Bath: "bath",
    Canyon: "canyon",
    Wall: "wall",
    Crossing: "crossing",
    Train: "train",
}

/// Surfaces and prints that all places share, unpacked.
pub struct Paper {
    /// Brightness, roughness and slope of twelve materials, one below the other.
    pub tiles: Vec<u8>,
    pub print: Vec<u8>,
}

pub const TILE: usize = 512;
pub const TILES: usize = 12;
pub const PRINT: usize = 2048;

fn paper() -> Result<Paper, String> {
    let open = |b: &[u8]| image::load_from_memory(b).map_err(|e| e.to_string());
    let sheet = open(include_bytes!("../../../../../assets/neon/tiles.webp"))?.into_luma8();
    if (sheet.width() as usize, sheet.height() as usize) != (TILE * 4, TILE * TILES) {
        return Err("tiles have the wrong size".into());
    }
    let px = sheet.as_raw();
    let tiles = (0..TILE * TILE * TILES * 4).map(|i| px[(i / 4 / TILE) * TILE * 4 + (i % 4) * TILE + (i / 4) % TILE]).collect();
    let print = open(include_bytes!("../../../../../assets/neon/print.webp"))?.into_rgba8();
    if (print.width() as usize, print.height() as usize) != (PRINT, PRINT) {
        return Err("prints have the wrong size".into());
    }
    // The graphics card counts from below.
    Ok(Paper { tiles, print: image::imageops::flip_vertical(&print).into_raw() })
}

/// A file that is unpacked once, by whoever needs it first; nothing if it is broken.
type Slot<T> = Arc<OnceLock<Option<Arc<T>>>>;

/// Everything that has been unpacked for the story. Lives as long as the story is told.
#[derive(Default)]
pub struct Library {
    paper: OnceLock<Option<Arc<Paper>>>,
    stages: Mutex<HashMap<Set, Slot<Stage>>>,
    models: Mutex<HashMap<Who, Slot<Model>>>,
    signs: OnceLock<Option<Arc<Signs>>>,
}

fn known<T>(name: &str, r: Result<T, String>) -> Option<T> {
    r.inspect_err(|e| tracing::error!("{name} cannot be read: {e}")).ok()
}

impl Library {
    pub fn paper(&self) -> Option<Arc<Paper>> {
        self.paper.get_or_init(|| known("paper", paper()).map(Arc::new)).clone()
    }

    pub fn stage(&self, set: Set) -> Option<Arc<Stage>> {
        let slot = Arc::clone(self.stages.lock().unwrap_or_else(|e| e.into_inner()).entry(set).or_default());
        slot.get_or_init(|| {
            let [file, light] = set.files();
            known("place", Stage::read(file, light)).map(Arc::new)
        })
        .clone()
    }

    pub fn model(&self, who: Who) -> Option<Arc<Model>> {
        let slot = Arc::clone(self.models.lock().unwrap_or_else(|e| e.into_inner()).entry(who).or_default());
        slot.get_or_init(|| known("figure", Model::read(who.file())).map(Arc::new)).clone()
    }

    pub fn signs(&self) -> Option<Arc<Signs>> {
        let read = || {
            let (index, raw) = unpack(include_bytes!("../../../../../assets/neon/signs.nm"))?;
            signs::read(index, &raw)
        };
        self.signs.get_or_init(|| known("signs", read()).map(Arc::new)).clone()
    }

    /// An empty one. All tests share theirs, because unpacking is slow without optimisation.
    pub fn fresh() -> Arc<Self> {
        #[cfg(test)]
        {
            static ALL: OnceLock<Arc<Library>> = OnceLock::new();
            Arc::clone(ALL.get_or_init(Arc::default))
        }
        #[cfg(not(test))]
        Arc::default()
    }

    /// Forgets the places that are not in the list.
    pub fn keep(&self, sets: &[Set]) {
        if cfg!(test) {
            return;
        }
        self.stages.lock().unwrap_or_else(|e| e.into_inner()).retain(|s, _| sets.contains(s));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_from_blender_can_be_read() {
        let library = Library::fresh();
        std::thread::scope(|s| {
            for set in Set::ALL {
                let library = &library;
                s.spawn(move || {
                    let stage = library.stage(*set).unwrap_or_else(|| panic!("{set:?} cannot be read"));
                    assert!(stage.mesh.count > 9000 && stage.solid <= stage.mesh.count, "{set:?}");
                    assert_eq!(stage.light.len(), stage.side * stage.side * if *set == Set::Street { 12 } else { 8 });
                    let corners = stage.mesh.corners.len() / CORNER;
                    assert!(stage.mesh.triangles.as_chunks::<4>().0.iter().all(|b| (u32::from_le_bytes(*b) as usize) < corners), "{set:?}");
                    let light = stage.light_at(v3(0.0, 0.0, 1.0), &[[1.0; 4]; GROUPS]);
                    assert!(light.as_flattened().iter().all(|v| v.is_finite() && *v >= 0.0), "{set:?} {light:?}");
                });
            }
        });
        for who in Who::ALL {
            let m = library.model(*who).unwrap_or_else(|| panic!("{who:?} cannot be read"));
            assert!(!m.parts.is_empty() && m.binds.len() == m.bones.len(), "{who:?}");
            assert!(m.parts.iter().all(|p| p.first + p.count <= m.mesh.count), "{who:?}");
            for c in 0..m.clips.len().max(1) {
                for i in 0..20 {
                    let stand = m.pose(c, i as f32 * 0.31).stand(&m, &[]);
                    assert!(stand.iter().all(|p| p.0.as_flattened().iter().all(|v| v.is_finite() && v.abs() < 100.0)), "{who:?} {c}");
                }
            }
        }
        let cat = library.model(Who::Cat).unwrap();
        for clip in ["sit", "crouch", "reach", "sleep", "walk"] {
            assert!(cat.clips.iter().any(|c| c.name == clip), "the cat cannot {clip}");
        }
        assert!(library.paper().is_some());
    }

    /// The app would move a joint without points, and nobody would see it.
    #[test]
    fn something_hangs_on_every_joint_the_app_moves() {
        let library = Library::fresh();
        for (who, joints) in [
            (Who::Walker, &["body", "leg.L", "leg.R", "umbrella"][..]),
            (Who::Speaker, &["low", "mid", "high"]),
            (Who::Swallow, &["head", "fold.L", "fold.R", "wing.L", "wing.R", "tip.L", "tip.R", "tail.L", "tail.R"]),
            (Who::Whale, &["spine.06", "spine.07", "fluke"]),
            (Who::Manta, &["tail.03", "tail.04"]),
            (Who::Jelly, &["rim"]),
        ] {
            let m = library.model(who).unwrap();
            for name in joints {
                let bone = m.bone(name).unwrap_or_else(|| panic!("{who:?} has no {name}"));
                let points = m.mesh.corners.as_chunks::<CORNER>().0.iter().filter(|c| (0..4).any(|i| usize::from(c[24 + i]) == bone && c[28 + i] > 0)).count();
                assert!(points > 10, "only {points} points hang on {name} of {who:?}");
            }
        }
    }

    #[test]
    fn signs_keep_their_tubes_in_every_pose() {
        let signs = Library::fresh().signs().expect("signs cannot be read");
        for name in ["cat_walk", "cat_sit", "cat_jump", "koi", "crane", "butterfly", "rabbit", "moon", "tulip", "daisy", "sprig", "sprout", "grass", "lotus", "sparkle"] {
            let sign = signs.get(name).unwrap_or_else(|| panic!("there is no {name}"));
            let points = sign.bent(0, sign.poses() - 1, 0.5);
            let (w, h) = (sign.size[0], sign.size[1]);
            assert!(points.iter().all(|p| p[0] > -0.1 && p[0] < w + 0.1 && p[1] > -0.1 && p[1] < h + 0.1), "{name}");
            assert_eq!(sign.parts(&points).map(|(_, l)| l.len()).sum::<usize>(), points.len());
            assert_eq!(sign.dots(&points, 200).len(), 200, "{name}");
        }
        // The walking cat bends into the jump.
        assert_eq!(signs["cat_walk"].bent(0, 0, 0.0).len(), signs["cat_jump"].bent(0, 0, 0.0).len());
    }
}
