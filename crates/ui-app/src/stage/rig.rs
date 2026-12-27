//! Cut-out puppet rigs: skeletons, forward/inverse kinematics and hair physics.
//!
//! Every bone matrix maps *bind pose → current pose* directly in rig space (canvas pixels), so the
//! vertex shader only blends up to four of them, and an untouched bone is simply its parent.

use std::collections::HashMap;
use std::ops::{Add, Mul, Sub};

use serde::Deserialize;

/// Upper bound on bones per character; mirrors `MAX_BONES` in `sprite.vert`.
pub const MAX_BONES: usize = 48;
pub const VERTEX_STRIDE: usize = 16;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

impl V2 {
    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }
    pub fn lerp(self, o: V2, t: f32) -> V2 {
        self + (o - self) * t
    }
}
impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        v2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        v2(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        v2(self.x * k, self.y * k)
    }
}

/// 2D affine transform: `x' = a·x + c·y + tx`, `y' = b·x + d·y + ty`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Affine {
    pub const IDENTITY: Affine = Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };

    /// Scales, then rotates around `from`, then puts `from` at `to`.
    pub fn pivot(from: V2, to: V2, rot: f32, scale: V2) -> Affine {
        let (s, c) = rot.sin_cos();
        let (a, b) = (c * scale.x, s * scale.x);
        let (cc, d) = (-s * scale.y, c * scale.y);
        Affine {
            a,
            b,
            c: cc,
            d,
            tx: to.x - a * from.x - cc * from.y,
            ty: to.y - b * from.x - d * from.y,
        }
    }

    pub fn apply(&self, p: V2) -> V2 {
        v2(
            self.a * p.x + self.c * p.y + self.tx,
            self.b * p.x + self.d * p.y + self.ty,
        )
    }

    /// `self ∘ rhs`: applies `rhs` first.
    pub fn then_inner(&self, rhs: &Affine) -> Affine {
        let t = self.apply(v2(rhs.tx, rhs.ty));
        Affine {
            a: self.a * rhs.a + self.c * rhs.b,
            b: self.b * rhs.a + self.d * rhs.b,
            c: self.a * rhs.c + self.c * rhs.d,
            d: self.b * rhs.c + self.d * rhs.d,
            tx: t.x,
            ty: t.y,
        }
    }

    /// Lays the line `from` on the line `to`, stretching only along it.
    pub fn span(from: (V2, V2), to: (V2, V2)) -> Affine {
        let (f, t) = (from.1 - from.0, to.1 - to.0);
        let flat = Affine::pivot(from.0, v2(0.0, 0.0), -f.angle(), v2(1.0, 1.0));
        Affine::pivot(v2(0.0, 0.0), to.0, t.angle(), v2(t.len() / f.len().max(1e-3), 1.0)).then_inner(&flat)
    }

    pub fn rotation(&self) -> f32 {
        self.b.atan2(self.a)
    }
}

#[derive(Debug, Clone)]
pub struct Joint {
    pub parent: Option<usize>,
    pub pos: V2,
    pub tip: V2,
}

/// One painted lock of hair: a strip of the atlas and the line it follows in the painting.
#[derive(Debug, Clone)]
pub struct Lock {
    /// Falls in front of the body instead of behind it.
    pub front: bool,
    pub bone: usize,
    pub width: f32,
    /// Left, root, right, tip.
    pub uv: [f32; 4],
    pub path: Vec<V2>,
}

#[derive(Debug, Clone)]
pub struct Skeleton {
    pub first_index: i32,
    pub index_count: i32,
    /// Where the front hair goes between the parts, as a position in the index buffer.
    pub hair_index: Option<i32>,
    pub locks: Vec<Lock>,
    /// Atlas strips with a few loose strands: left, root, right, tip.
    pub wisps: Vec<[f32; 4]>,
    pub joints: Vec<Joint>,
    names: HashMap<String, usize>,
}

impl Skeleton {
    pub fn bone(&self, name: &str) -> Option<usize> {
        self.names.get(name).copied()
    }

    pub fn joint(&self, b: usize) -> V2 {
        self.joints[b].pos
    }
}

#[derive(Deserialize)]
struct BoneJson {
    name: String,
    parent: i32,
    x: f32,
    y: f32,
    ex: f32,
    ey: f32,
}

#[derive(Deserialize)]
struct LockJson {
    group: String,
    bone: usize,
    width: f32,
    uv: [f32; 4],
    path: Vec<[f32; 2]>,
}

#[derive(Deserialize)]
struct CharacterJson {
    name: String,
    first: i32,
    count: i32,
    bones: Vec<BoneJson>,
    hair: Option<i32>,
    #[serde(default)]
    locks: Vec<LockJson>,
    #[serde(default)]
    wisps: Vec<[f32; 4]>,
}

#[derive(Deserialize)]
struct RigsJson {
    characters: Vec<CharacterJson>,
}

/// Parses the skeleton file into `name → skeleton`.
pub fn parse_skeletons(json: &str) -> Result<HashMap<String, Skeleton>, String> {
    let raw: RigsJson = serde_json::from_str(json).map_err(|e| format!("rigs.json: {e}"))?;
    let mut out = HashMap::new();
    for c in raw.characters {
        if c.bones.len() > MAX_BONES {
            return Err(format!("{}: too many bones", c.name));
        }
        let mut names = HashMap::new();
        let mut joints = Vec::with_capacity(c.bones.len());
        for (i, b) in c.bones.into_iter().enumerate() {
            let parent = usize::try_from(b.parent).ok();
            if parent.is_some_and(|p| p >= i) {
                return Err(format!("{}: bone {} listed before its parent", c.name, b.name));
            }
            names.insert(b.name, i);
            joints.push(Joint { parent, pos: v2(b.x, b.y), tip: v2(b.ex, b.ey) });
        }
        if c.locks.iter().any(|l| l.bone >= joints.len() || l.path.len() < 3) {
            return Err(format!("{}: broken lock of hair", c.name));
        }
        let locks = c
            .locks
            .into_iter()
            .map(|l| Lock {
                front: l.group == "front",
                bone: l.bone,
                width: l.width,
                uv: l.uv,
                path: l.path.iter().map(|p| v2(p[0], p[1])).collect(),
            })
            .collect();
        out.insert(
            c.name,
            Skeleton { first_index: c.first, index_count: c.count, hair_index: c.hair, locks, wisps: c.wisps, joints, names },
        );
    }
    Ok(out)
}

/// Splits the mesh blob into raw vertex and index bytes.
pub fn parse_mesh(blob: &[u8]) -> Result<(&[u8], &[u8]), String> {
    let word = |o: usize| -> Option<usize> {
        let b = blob.get(o..o + 4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    if blob.get(..4) != Some(b"RRIG".as_slice()) {
        return Err("rigs.bin: bad magic".into());
    }
    let (nv, ni) = (word(4).ok_or("rigs.bin: short")?, word(8).ok_or("rigs.bin: short")?);
    let split = 12 + nv * VERTEX_STRIDE;
    if blob.len() != split + ni * 2 {
        return Err("rigs.bin: size mismatch".into());
    }
    Ok((&blob[12..split], &blob[split..]))
}

/// Bone matrices of one character for one frame. Bones have to be posed parent-first.
#[derive(Debug, Clone, Default)]
pub struct Pose {
    m: Vec<Option<Affine>>,
}

impl Pose {
    pub fn begin(&mut self, sk: &Skeleton) {
        self.m.clear();
        self.m.resize(sk.joints.len(), None);
    }

    /// Current matrix of a bone, falling back to the closest posed ancestor.
    pub fn at(&self, sk: &Skeleton, mut b: usize) -> Affine {
        loop {
            if let Some(m) = self.m[b] {
                return m;
            }
            match sk.joints[b].parent {
                Some(p) => b = p,
                None => return Affine::IDENTITY,
            }
        }
    }

    pub fn point(&self, sk: &Skeleton, b: usize, p: V2) -> V2 {
        self.at(sk, b).apply(p)
    }

    pub fn set(&mut self, b: usize, m: Affine) {
        self.m[b] = Some(m);
    }

    /// Rotates a bone around its joint, relative to its parent.
    pub fn turn(&mut self, sk: &Skeleton, b: usize, rot: f32) {
        self.turn_with(sk, b, rot, v2(0.0, 0.0), v2(1.0, 1.0));
    }

    pub fn turn_with(&mut self, sk: &Skeleton, b: usize, rot: f32, shift: V2, scale: V2) {
        let j = sk.joint(b);
        let parent = sk.joints[b].parent.map_or(Affine::IDENTITY, |p| self.at(sk, p));
        self.m[b] = Some(parent.then_inner(&Affine::pivot(j, j + shift, rot, scale)));
    }

    /// Two-bone IK: moves `lower`'s far end (`end`, in bind space) to `target`, bending the same way
    /// as the painted pose. Returns the rotation of the lower bone.
    pub fn reach(&mut self, sk: &Skeleton, upper: usize, lower: usize, end: V2, target: V2) -> f32 {
        let (ju, jl) = (sk.joint(upper), sk.joint(lower));
        let hip = sk.joints[upper].parent.map_or(ju, |p| self.point(sk, p, ju));
        let (l1, l2) = ((jl - ju).len(), (end - jl).len());
        let to = target - hip;
        let dist = to.len().max(1e-3);
        // Let the limb stretch a hair instead of popping when it is fully extended.
        let stretch = (dist / ((l1 + l2) * 0.998)).clamp(1.0, 1.06);
        let (l1s, l2s) = (l1 * stretch, l2 * stretch);
        let d = dist.clamp((l1s - l2s).abs() + 1e-3, l1s + l2s - 1e-3);
        let rest = (jl - ju).x * (end - ju).y - (jl - ju).y * (end - ju).x;
        let side = if rest >= 0.0 { -1.0 } else { 1.0 };
        let cos = ((l1s * l1s + d * d - l2s * l2s) / (2.0 * l1s * d)).clamp(-1.0, 1.0);
        let up_ang = to.angle() + side * cos.acos();
        let knee = hip + v2(up_ang.cos(), up_ang.sin()) * l1s;
        let r1 = up_ang - (jl - ju).angle();
        let r2 = (target - knee).angle() - (end - jl).angle();
        self.m[upper] = Some(Affine::pivot(ju, hip, r1, v2(1.0, 1.0)));
        self.m[lower] = Some(Affine::pivot(jl, knee, r2, v2(1.0, 1.0)));
        r2
    }

    /// Writes the final matrices, placed on stage by `place`.
    pub fn emit(&self, sk: &Skeleton, place: &Affine, out: &mut [[f32; 4]]) {
        for b in 0..sk.joints.len().min(MAX_BONES) {
            let m = place.then_inner(&self.at(sk, b));
            out[b * 2] = [m.a, m.c, m.tx, 0.0];
            out[b * 2 + 1] = [m.b, m.d, m.ty, 0.0];
        }
    }
}

/// One lock of hair (or any dangling chain): position-based dynamics pulled towards its painted shape.
#[derive(Debug, Clone)]
pub struct Strand {
    bones: Vec<usize>,
    pts: Vec<(V2, V2)>,
    ready: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct StrandFeel {
    /// Pull back to the painted shape (per second²) at the root and at the tip.
    pub stiff_root: f32,
    pub stiff_tip: f32,
    pub damping: f32,
    pub force: V2,
    /// Largest bend per joint in radians.
    pub max_bend: f32,
}

pub fn wrap_angle(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

impl Strand {
    pub fn find(sk: &Skeleton, prefix: &str) -> Option<Strand> {
        let bones: Vec<usize> = (0..6).map_while(|i| sk.bone(&format!("{prefix}{i}"))).collect();
        let n = bones.len();
        (n > 0).then(|| Strand { bones, pts: vec![Default::default(); n + 1], ready: false })
    }

    pub fn step(&mut self, sk: &Skeleton, pose: &mut Pose, dt: f32, feel: StrandFeel) {
        let Some(anchor) = sk.joints[self.bones[0]].parent else { return };
        let head = pose.at(sk, anchor);
        let n = self.bones.len();
        let rest = |i: usize| {
            if i < n { sk.joint(self.bones[i]) } else { sk.joints[self.bones[n - 1]].tip }
        };
        if !self.ready {
            self.ready = true;
            for (i, p) in self.pts.iter_mut().enumerate().take(n + 1) {
                *p = (head.apply(rest(i)), v2(0.0, 0.0));
            }
        }
        // Substeps keep the springs stable when the frame rate drops.
        let steps = (dt / 0.009).ceil().clamp(1.0, 8.0);
        let h = dt / steps;
        for _ in 0..steps as usize {
            self.pts[0] = (head.apply(rest(0)), v2(0.0, 0.0));
            // How far the chain has turned away from its painted direction so far.
            let mut turned = head.rotation();
            for i in 1..=n {
                let k = i as f32 / n as f32;
                let stiff = feel.stiff_root + (feel.stiff_tip - feel.stiff_root) * k;
                let (p, v) = self.pts[i];
                let goal = head.apply(rest(i));
                let v = (v + ((goal - p) * stiff + feel.force * k) * h) * (-feel.damping * h).exp();
                let q = p + v * h;
                let prev = self.pts[i - 1].0;
                let bone = rest(i) - rest(i - 1);
                // Each joint only bends so far, otherwise the painted lock folds over itself.
                let straight = bone.angle() + turned;
                let bend = wrap_angle((q - prev).angle() - straight).clamp(-feel.max_bend, feel.max_bend);
                turned += bend;
                let a = straight + bend;
                let q2 = prev + v2(a.cos(), a.sin()) * bone.len();
                self.pts[i] = (q2, (q2 - p) * (1.0 / h.max(1e-4)));
            }
        }
        for i in 0..n {
            let (a, b) = (self.pts[i].0, self.pts[i + 1].0);
            let rot = (b - a).angle() - (rest(i + 1) - rest(i)).angle();
            pose.set(self.bones[i], Affine::pivot(rest(i), a, rot, v2(1.0, 1.0)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg() -> Skeleton {
        let j = |p: Option<usize>, x: f32, y: f32| Joint { parent: p, pos: v2(x, y), tip: v2(x, y) };
        Skeleton {
            first_index: 0,
            index_count: 0,
            hair_index: None,
            locks: Vec::new(),
            wisps: Vec::new(),
            joints: vec![j(None, 0.0, 0.0), j(Some(0), 0.0, 0.0), j(Some(1), 12.0, 50.0), j(Some(2), 0.0, 100.0)],
            names: HashMap::new(),
        }
    }

    #[test]
    fn affine_pivot_and_composition() {
        let quarter = std::f32::consts::FRAC_PI_2;
        let m = Affine::pivot(v2(1.0, 1.0), v2(5.0, 5.0), quarter, v2(1.0, 1.0));
        let p = m.apply(v2(2.0, 1.0));
        assert!((p.x - 5.0).abs() < 1e-5 && (p.y - 6.0).abs() < 1e-5, "{p:?}");
        let both = m.then_inner(&m);
        let (x, y) = (both.apply(v2(0.3, -2.0)), m.apply(m.apply(v2(0.3, -2.0))));
        assert!((x - y).len() < 1e-4);
    }

    #[test]
    fn ik_plants_the_foot_while_the_hip_moves() {
        let sk = leg();
        for (dx, dy) in [(0.0, 0.0), (15.0, 20.0), (-20.0, 8.0), (5.0, 45.0)] {
            let mut pose = Pose::default();
            pose.begin(&sk);
            pose.turn_with(&sk, 0, 0.1, v2(dx, dy), v2(1.0, 1.0));
            let foot = v2(0.0, 100.0);
            pose.reach(&sk, 1, 2, foot, foot);
            assert!((pose.point(&sk, 2, foot) - foot).len() < 0.6, "hip ({dx},{dy})");
            // Upper and lower leg still meet at the knee.
            let knee = sk.joint(2);
            assert!((pose.point(&sk, 1, knee) - pose.point(&sk, 2, knee)).len() < 0.5);
        }
    }

    #[test]
    fn shipped_rigs_are_consistent() {
        let skeletons = parse_skeletons(super::super::assets::RIGS_JSON).unwrap();
        let (verts, idx) = parse_mesh(super::super::assets::RIGS_BIN).unwrap();
        let nv = verts.len() / VERTEX_STRIDE;
        for i in idx.as_chunks::<2>().0 {
            assert!((u16::from_le_bytes(*i) as usize) < nv);
        }
        for (name, sk) in &skeletons {
            assert!((sk.first_index + sk.index_count) as usize * 2 <= idx.len(), "{name}");
            assert_eq!(sk.hair_index.is_some(), !sk.locks.is_empty(), "{name}");
            assert!(sk.hair_index.is_none_or(|h| h > sk.first_index && h < sk.first_index + sk.index_count && h % 3 == 0), "{name}");
            for i in idx[sk.first_index as usize * 2..][..sk.index_count as usize * 2].as_chunks::<2>().0 {
                let v = &verts[u16::from_le_bytes(*i) as usize * VERTEX_STRIDE..][..VERTEX_STRIDE];
                let bones_ok = (0..4).all(|k| v[12 + k] == 0 || (v[8 + k] as usize) < sk.joints.len());
                assert!(bones_ok, "{name}: weight on a missing bone");
                assert_eq!(v[12..16].iter().map(|&w| u32::from(w)).sum::<u32>(), 255, "{name}");
            }
        }
    }
}
