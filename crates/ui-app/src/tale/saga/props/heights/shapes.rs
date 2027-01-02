//! Shapes that caves, ruins and mountain tops have in common: broken rock, crystals, blades, skulls,
//! chains, torn cloth and blocks of stone.

use std::f32::consts::PI;

use egui::{Vec2, vec2};

use crate::progress_bar::scene::rng::{Rgb, Rng, lerp, mix_rgb};
use crate::tale::saga::air::{Hue, Hues, linear, screen};
use crate::tale::saga::paper::{Desk, Lay, Line, Paint, Stuff, curve, disc, inset, lay, poly, slab, strip};
use crate::tale::saga::props::Item;

/// The papers of the heights, mixed once for everything that is cut from them.
#[derive(Clone, Copy)]
pub struct Inks {
    pub rock: Paint,
    pub dark: Paint,
    /// Nearly black: obsidian, soot, shapes in front.
    pub black: Paint,
    pub wood: Paint,
    pub iron: Paint,
    pub steel: Paint,
    pub gold: Paint,
    pub bone: Paint,
    pub moss: Paint,
    pub snow: Paint,
    pub cloth: Paint,
    pub lining: Paint,
    /// Crystals: they shine by themselves.
    pub gem: Paint,
    /// Lava, from its red skin to its white heart.
    pub ember: Paint,
    pub fire: Paint,
    pub core: Paint,
}

impl Inks {
    pub fn new(hues: &Hues) -> Self {
        let c = |h: Hue| screen(hues[h]);
        let paper = |h: Hue| Paint::new(c(h));
        let strong = |c: Rgb| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
        let (fire, leaf, front) = (c(Hue::Fire), c(Hue::Leaf0), c(Hue::Front));
        // Crystals take the strongest colour that is not green or brown, as bright as it can be.
        let gem = if strong(c(Hue::Water)) > strong(c(Hue::Disc)) { c(Hue::Water) } else { c(Hue::Disc) };
        let top = gem[0].max(gem[1]).max(gem[2]).max(0.1);
        let gem = gem.map(|v| v / top);
        let ember = if leaf[0] > 0.7 { mix_rgb(leaf, fire, 0.15) } else { mix_rgb(fire, [0.78, 0.09, 0.05], 0.66) };
        let hot = |c: Rgb, k: f32| Paint::new(c).glow(k).of(Stuff::Tissue);
        Self {
            rock: paper(Hue::Stone).of(Stuff::Crumpled),
            dark: paper(Hue::Stone2).of(Stuff::Crumpled),
            black: paper(Hue::Front).of(Stuff::Crumpled),
            wood: paper(Hue::Trunk).shade(0.08).of(Stuff::Bark),
            iron: Paint::new(mix_rgb(front, [0.34, 0.35, 0.39], 0.6)).foil(0.45),
            steel: Paint::new(mix_rgb(c(Hue::Stone), [0.82, 0.85, 0.90], 0.75)).foil(0.8),
            gold: Paint::new(mix_rgb(fire, [0.98, 0.74, 0.24], 0.6)).foil(0.8),
            bone: Paint::new(mix_rgb([0.91, 0.87, 0.77], c(Hue::Cloud2), 0.25)),
            moss: paper(Hue::Turf).of(Stuff::Rough),
            snow: Paint::new([0.96, 0.97, 1.0]).of(Stuff::Rough),
            cloth: paper(Hue::Leaf0).of(Stuff::Cloth),
            lining: paper(Hue::Leaf2).of(Stuff::Cloth),
            gem: Paint { edge: mix_rgb(gem, [1.0; 3], 0.55), ..hot(gem, 0.38) },
            ember: hot(ember, 0.55),
            fire: hot(fire, 0.9),
            core: hot(mix_rgb(fire, [1.0, 0.95, 0.72], 0.65), 1.0),
        }
    }

    /// What crystals throw on everything around them. Weak, because it falls on themselves as well and
    /// turns them white.
    pub fn gem_light(&self) -> Rgb {
        linear(self.gem.top).map(|v| 0.10 + v * 1.3)
    }
}

// ============================================================================
// Cutting
// ============================================================================

pub fn bounds(l: &[Vec2]) -> (Vec2, Vec2) {
    l.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)))
}

/// Does a shape cover this point?
pub fn holds(l: &[Vec2], p: Vec2) -> bool {
    let n = l.len();
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            odd = !odd;
        }
    }
    odd
}

/// The part of a shape that lies on the side `way` of the point `at`.
pub fn part(l: &[Vec2], at: Vec2, way: Vec2) -> Line {
    let n = l.len();
    let mut out = Line::with_capacity(n + 4);
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        let (fa, fb) = ((a - at).dot(way), (b - at).dot(way));
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa >= 0.0) != (fb >= 0.0) {
            out.push(a + (b - a) * (fa / (fa - fb)));
        }
    }
    out
}

/// Teeth along the straight side where a shape was parted at `at`.
pub fn fray(l: &[Vec2], at: Vec2, way: Vec2, size: f32, deep: f32, rng: &mut Rng) -> Line {
    let n = l.len();
    let on = |p: Vec2| ((p - at).dot(way)).abs() < 1e-3;
    let mut out = Line::with_capacity(n + 24);
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        out.push(a);
        let long = (b - a).length();
        if !(on(a) && on(b)) || long < size * 0.5 {
            continue;
        }
        let count = (long / size).round().clamp(1.0, 24.0) as usize;
        for k in 0..count {
            let t = (k as f32 + rng.range(0.3, 0.7)) / count as f32;
            out.push(a + (b - a) * t - way * (deep * rng.range(0.3, 1.0)));
            if k + 1 < count {
                out.push(a + (b - a) * ((k + 1) as f32 / count as f32) - way * (deep * rng.range(-0.25, 0.2)));
            }
        }
    }
    out
}

/// Breaks every long side of a shape into sharp pieces, about `step` long, that jut out by `deep`.
pub fn broken(l: &[Vec2], step: f32, deep: f32, rng: &mut Rng) -> Line {
    let n = l.len();
    let mut out = Line::with_capacity(n * 4);
    for i in 0..n {
        broken_side(&mut out, l[i], l[(i + 1) % n], step, deep, rng);
    }
    out
}

/// The same for a line with two ends.
pub fn cracked(l: &[Vec2], step: f32, deep: f32, rng: &mut Rng) -> Line {
    let mut out = Line::with_capacity(l.len() * 4);
    for w in l.windows(2) {
        broken_side(&mut out, w[0], w[1], step, deep, rng);
    }
    out.extend(l.last());
    out
}

fn broken_side(out: &mut Line, a: Vec2, b: Vec2, step: f32, deep: f32, rng: &mut Rng) {
    let d = b - a;
    let long = d.length();
    let count = (long / step).round().clamp(1.0, 40.0) as usize;
    let side = vec2(d.y, -d.x) / long.max(1e-4);
    out.push(a);
    for k in 1..count {
        let t = (k as f32 + 0.30 * rng.signed()) / count as f32;
        let by = if k % 2 == 1 { rng.range(0.2, 1.0) } else { rng.range(-0.8, 0.05) };
        out.push(a + d * t + side * (by * deep));
    }
}

/// Broken teeth on the way from `a` to `b`, up to `deep` long, that point to the right of the way.
pub fn fangs(a: Vec2, b: Vec2, n: usize, deep: f32, rng: &mut Rng) -> Line {
    let d = b - a;
    let side = vec2(d.y, -d.x) / d.length().max(1e-4);
    let mut out = vec![a];
    for i in 0..n {
        let at = |t: f32, by: f32| a + d * ((i as f32 + t) / n as f32) + side * (deep * by);
        let long = rng.range(0.25, 1.0) * if rng.chance(0.3) { 1.0 } else { 0.62 };
        let tip = rng.range(0.38, 0.62);
        if rng.chance(0.5) {
            out.push(at(tip - 0.20, long * 0.45));
            out.push(at(tip - 0.13, long * 0.55));
        }
        out.push(at(tip, long));
        out.push(at(tip + 0.15, long * rng.range(0.30, 0.5)));
        if i + 1 < n {
            out.push(at(1.0, rng.range(-0.12, 0.10)));
        }
    }
    out.push(b);
    out
}

/// The way of an arch from its right foot over the top to its left one. A sharp one has a point.
pub fn arch(w: f32, spring: f32, rise: f32, n: usize, sharp: bool) -> Line {
    let mut out = vec![vec2(w * 0.5, 0.0)];
    out.extend((0..=n).map(|i| {
        let u = (i as f32 / n as f32 * PI).cos();
        let y = if sharp { (1.0 - ((u.abs() + 1.0) * 0.5).powi(2)) / 0.75 } else { 1.0 - u * u };
        vec2(u * w * 0.5, spring + rise * y.max(0.0).sqrt())
    }));
    out.push(vec2(-w * 0.5, 0.0));
    out
}

/// The shape between two lines that run the same way.
pub fn between(outer: &[Vec2], inner: &[Vec2]) -> Line {
    outer.iter().chain(inner.iter().rev()).copied().collect()
}

// ============================================================================
// Rock
// ============================================================================

/// Crumpled paper that was folded a few times: faces in the light on the left, in the shade on the right.
pub fn rock(d: &mut Desk, l: &[Vec2], z: f32, paint: Paint, folds: usize, rng: &mut Rng) {
    folded(d, l, z, paint, folds, bounds(l), rng);
}

/// Rock on the crest of a hill. It has a long root and is folded only where it looks out of the hill.
pub fn crag(d: &mut Desk, l: &[Vec2], paint: Paint, rng: &mut Rng) {
    let (lo, hi) = bounds(l);
    folded(d, l, 0.0, paint, 1, (vec2(lo.x, -0.3), hi), rng);
}

/// Folds go through the middle between the corners `lo` and `hi`.
fn folded(d: &mut Desk, l: &[Vec2], z: f32, paint: Paint, folds: usize, (lo, hi): (Vec2, Vec2), rng: &mut Rng) {
    let step = d.thick * 1.2;
    d.lay(l, z, paint.tilt(-0.2, 0.15));
    let inner = inset(l, d.edge * 1.8);
    for i in 0..folds {
        let shade = i % 3 != 1;
        let way = Vec2::angled(if shade { rng.range(-0.95, 0.10) } else { rng.range(2.2, 2.9) });
        let out = 0.02 + 0.09 * i as f32 + 0.06 * rng.unit();
        let at = lo + (hi - lo) * 0.5 + vec2((hi.x - lo.x) * way.x, (hi.y - lo.y) * way.y) * out;
        let k = if shade { -0.17 - 0.09 * i as f32 } else { 0.12 };
        d.lay(&part(&inner, at, way), z + step * (i + 1) as f32, paint.shade(k).tilt(way.x * 0.55, way.y * 0.35));
    }
}

/// A cliff folded into `n` upright strips, lit and shaded in turns. `odd` is the paper of a few of them.
pub fn pleats(d: &mut Desk, l: &[Vec2], z: f32, paint: Paint, odd: Paint, n: usize, slant: f32, rng: &mut Rng) {
    d.lay(l, z, paint);
    let (lo, hi) = bounds(l);
    let inner = inset(l, d.edge * 1.6);
    let step = d.thick * 1.15;
    let line = |i: usize, rng: &mut Rng| -> (Vec2, Vec2) {
        let x = lerp(lo.x, hi.x, (i as f32 + 0.32 * rng.signed()) / n as f32);
        (vec2(x, lerp(lo.y, hi.y, 0.45)), Vec2::angled(slant + 0.13 * rng.signed()))
    };
    let mut left = line(0, rng);
    left.0.x = lo.x - 1.0;
    for i in 0..n {
        let mut right = line(i + 1, rng);
        if i + 1 == n {
            right.0.x = hi.x + 1.0;
        }
        let one = part(&part(&inner, left.0, left.1), right.0, -right.1);
        let base = if rng.chance(0.22) { odd } else { paint };
        let k = if i % 2 == 0 { rng.range(0.03, 0.12) } else { rng.range(-0.30, -0.14) };
        let tilt = if i % 2 == 0 { -0.35 } else { 0.5 };
        d.lay(&one, z + step * (1 + i % 2) as f32, base.shade(k).tilt(tilt, 0.06));
        left = right;
    }
}

/// How deep the things on the crest of a hill reach into it. Close to its ends a hill falls away steeply,
/// and their feet would hang in the air there.
pub const CREST: f32 = 4.5;

/// A needle of rock: `w` wide at the ground, `h` high, its tip `lean` to the side, `root` metres in the ground.
pub fn needle(w: f32, h: f32, lean: f32, root: f32, rng: &mut Rng) -> Line {
    let n = ((h / w.max(0.05)) as usize).clamp(2, 6);
    let mut side = |s: f32| -> Line {
        let mut out = vec![vec2(s * w * 0.56, -root)];
        for i in 0..n {
            let t = (i as f32 + rng.range(0.05, 0.55)) / n as f32;
            let half = w * 0.5 * (1.0 - t).max(0.0).powf(0.85);
            let x = lean * t * t;
            out.push(vec2(x + s * half * rng.range(0.94, 1.16), h * t));
            // It breaks off in steps.
            out.push(vec2(x + s * half * rng.range(0.62, 0.84), h * (t + rng.range(0.02, 0.07))));
        }
        out
    };
    let mut l = side(1.0);
    let mut left = side(-1.0);
    l.push(vec2(lean, h));
    left.reverse();
    l.extend(left);
    l
}

/// Needles that stand close together: the tallest at the back, small ones in front.
pub fn needles(d: &mut Desk, w: f32, h: f32, n: usize, paint: Paint, root: f32, rng: &mut Rng) -> Vec<(Vec2, f32)> {
    let mut tips = Vec::new();
    for i in 0..n {
        let t = i as f32 / n.max(1) as f32;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (x, tall) = (side * t * w * 0.5 * rng.range(0.7, 1.0), h * lerp(1.0, 0.24, t) * rng.range(0.88, 1.06));
        let (wide, lean) = ((tall * rng.range(0.20, 0.30)).max(w * 0.10), x * 0.30 + 0.06 * tall * rng.signed());
        let l = needle(wide, tall, lean, root, rng);
        d.on(lay(x, 0.0).z(0.11 * i as f32), |d| rock(d, &l, 0.0, paint.shade(0.05 - 0.10 * (i % 3) as f32), 2, rng));
        tips.push((vec2(x + lean, tall), wide));
    }
    tips
}

/// What settles on top of something with one peak: snow, moss or ash, `deep` metres down, torn below.
pub fn settle(d: &mut Desk, l: &[Vec2], deep: f32, z: f32, paint: Paint, rng: &mut Rng) {
    let (lo, hi) = bounds(l);
    let way = Vec2::angled(PI * 0.5 + 0.22 * rng.signed());
    let at = vec2((lo.x + hi.x) * 0.5, hi.y - deep);
    let top = part(l, at, way);
    let top = fray(&top, at, way, deep * 0.55, deep * 0.6, rng);
    d.lay(&inset(&top, -d.edge * 0.9), z, paint);
}

/// One great crystal with three sides.
pub fn crystal(d: &mut Desk, place: Lay, w: f32, h: f32, paint: Paint) {
    d.on(place, |d| {
        let (a, b, z) = (w * 0.5, h - w * 0.85, d.thick * 1.1);
        d.lay(&poly(&[(-a, 0.0), (a, 0.0), (a, b - w * 0.25), (w * 0.12, h), (-a, b)]), 0.0, paint);
        d.lay(&poly(&[(-a * 0.86, 0.0), (-a * 0.30, 0.0), (-a * 0.24, b - w * 0.12), (w * 0.09, h - w * 0.10), (-a * 0.88, b)]), z, paint.shade(0.26).tilt(-0.4, 0.2));
        d.lay(&poly(&[(a * 0.42, 0.0), (a * 0.90, 0.0), (a * 0.90, b - w * 0.24), (w * 0.16, h - w * 0.14), (a * 0.46, b - w * 0.35)]), z, paint.shade(-0.42).tilt(0.5, 0.0));
    });
}

/// Crystals from one root: the tallest in the middle, the others lean away in front of it.
pub fn cluster(d: &mut Desk, place: Lay, w: f32, h: f32, n: usize, paint: Paint, rng: &mut Rng) {
    d.on(place, |d| {
        for i in 0..n {
            let t = i as f32 / (n.max(2) - 1) as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let tall = h * lerp(1.0, 0.34, t) * rng.range(0.88, 1.04);
            let place = lay(side * t * w * 0.34, -0.05).turn(-side * t * rng.range(0.50, 0.95)).z(i as f32 * d.thick * 2.4);
            crystal(d, place, tall * rng.range(0.17, 0.24), tall, paint.shade(rng.range(-0.22, 0.12)));
        }
    });
}

/// A crack that something hot shines through: it wanders from `from` to `to`, splits on its way and is
/// thin at both ends. `w` is its width in the middle.
pub fn vein(d: &mut Desk, from: Vec2, to: Vec2, w: f32, z: f32, skin: Paint, hot: Paint, rng: &mut Rng) {
    let long = (to - from).length().max(1e-3);
    let along = (to - from) / long;
    let side = vec2(along.y, -along.x);
    let n = (long / (w * 5.0)).round().clamp(3.0, 9.0) as usize;
    let mut off = 0.0;
    let way: Line = (0..=n)
        .map(|i| {
            // It follows the way it had and only sometimes jumps aside.
            off = if i == 0 { 0.0 } else { off * 0.6 + w * 1.6 * rng.signed() };
            from + along * (long * i as f32 / n as f32) + side * off
        })
        .collect();
    let belly = |t: f32| w * (0.22 + 0.88 * (t * PI).sin().max(0.0).sqrt());
    d.lay(&ribbon(&way, 0.25, rng, |t| belly(t) * 1.8), z, skin);
    d.lay(&ribbon(&way, 0.35, rng, belly), z + d.thick, hot);
    for (i, s) in [(1, -1.0), (n / 2, 1.0), (n * 3 / 4, -1.0)] {
        let s = if rng.chance(0.8) { s } else { -s };
        let far = w * rng.range(2.5, 7.0);
        let knee = way[i] + along * (far * 0.40) + side * (s * far * 0.55);
        let end = knee + along * (far * 0.75) + side * (s * far * rng.range(-0.05, 0.35));
        d.lay(&ribbon(&[way[i], knee, end], 0.2, rng, |t| w * (0.75 - 0.63 * t)), z + d.thick, hot);
    }
}

// ============================================================================
// Things
// ============================================================================

/// A sword on its tip: the tip is the place, the pommel is `long` metres above it.
pub fn sword(d: &mut Desk, place: Lay, long: f32, steel: Paint, hilt: Paint) {
    d.on(place, |d| {
        let (w, b, z) = (long * 0.040, long * 0.76, d.thick);
        d.lay(&poly(&[(0.0, 0.0), (w, long * 0.10), (w * 1.12, b), (-w * 1.12, b), (-w, long * 0.10)]), 0.0, steel.tilt(-0.3, 0.1));
        d.lay(&poly(&[(0.0, long * 0.02), (w * 0.88, long * 0.105), (w, b), (0.0, b)]), z, steel.shade(-0.38).tilt(0.5, 0.0));
        d.lay(&poly(&[(-w * 0.62, b), (w * 0.62, b), (w * 0.5, long * 0.95), (-w * 0.5, long * 0.95)]), z * 1.5, hilt.shade(-0.3));
        // The guard is pointed and bent towards the blade.
        d.lay(&poly(&[(-long * 0.155, b - long * 0.05), (-long * 0.05, b - long * 0.004), (long * 0.05, b - long * 0.004), (long * 0.155, b - long * 0.05), (long * 0.11, b + long * 0.032), (-long * 0.11, b + long * 0.032)]), z * 2.4, hilt);
        d.lay(&poly(&[(0.0, long * 0.92), (w * 1.05, long * 0.96), (0.0, long), (-w * 1.05, long * 0.96)]), z * 2.6, hilt.shade(0.22));
    });
}

/// A skull from the front, one unit high.
pub fn skull(d: &mut Desk, place: Lay, bone: Paint, hollow: Paint) {
    d.on(place, |d| {
        let z = d.thick;
        d.lay(&poly(&[(-0.19, 0.0), (0.19, 0.0), (0.23, 0.22), (0.37, 0.32), (0.43, 0.64), (0.30, 0.92), (0.0, 1.0), (-0.30, 0.92), (-0.43, 0.64), (-0.37, 0.32), (-0.23, 0.22)]), 0.0, bone);
        d.lay(&poly(&[(0.05, 0.96), (0.29, 0.89), (0.40, 0.64), (0.34, 0.34), (0.20, 0.50)]), z, bone.shade(-0.22).tilt(0.5, 0.0));
        for s in [-1.0, 1.0] {
            d.lay(&poly(&[(s * 0.07, 0.42), (s * 0.28, 0.36), (s * 0.33, 0.58), (s * 0.11, 0.53)]), z * 2.0, hollow);
        }
        d.lay(&poly(&[(-0.06, 0.24), (0.06, 0.24), (0.0, 0.40)]), z * 2.0, hollow);
        for x in [-0.09, 0.0, 0.09] {
            d.lay(&poly(&[(x - 0.014, 0.0), (x + 0.014, 0.0), (x + 0.012, 0.15), (x - 0.012, 0.15)]), z, hollow);
        }
    });
}

/// A long bone with split ends, one unit long around its middle.
pub fn bone(d: &mut Desk, place: Lay, paint: Paint) {
    d.on(place, |d| {
        d.lay(&poly(&[(-0.50, -0.11), (-0.40, -0.04), (0.40, -0.04), (0.50, -0.11), (0.55, -0.03), (0.50, 0.01), (0.54, 0.07), (0.46, 0.11), (0.38, 0.04), (-0.39, 0.04), (-0.47, 0.11), (-0.54, 0.06), (-0.50, 0.0), (-0.55, -0.05)]), 0.0, paint);
    });
}

/// A horn that starts `w` wide at the first point and ends in a tip; its lower half lies in the shade.
pub fn horn(d: &mut Desk, way: &[Vec2], w: f32, z: f32, paint: Paint) {
    let l = curve(way, 3);
    d.lay(&strip(&l, w, 0.0), z, paint);
    let low: Line = l.iter().enumerate().map(|(i, p)| {
        let to = l[(i + 1).min(l.len() - 1)] - l[i.saturating_sub(1)];
        let k = 1.0 - i as f32 / (l.len() - 1).max(1) as f32;
        *p + vec2(to.y, -to.x) / to.length().max(1e-4) * (w * 0.22 * k)
    }).collect();
    d.lay(&strip(&low, w * 0.46, 0.0), z + d.thick, paint.shade(-0.3).tilt(0.3, -0.4));
}

/// Ribs around a spine, one unit high, open at the bottom. `n` on every side.
pub fn ribs(d: &mut Desk, place: Lay, n: usize, bone: Paint) {
    d.on(place, |d| {
        let z = d.thick;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (y, w) = (0.92 - 0.78 * t, 0.42 - 0.13 * (t - 0.35).abs());
            for s in [-1.0f32, 1.0] {
                let l = curve(&[vec2(s * 0.03, y), vec2(s * w * 0.75, y + 0.02), vec2(s * w, y - 0.10), vec2(s * w * 0.62, y - 0.22)], 3);
                d.lay(&strip(&l, 0.085, 0.025), z * (1 + i % 2) as f32, if s > 0.0 { bone.shade(-0.18) } else { bone });
            }
        }
        d.lay(&poly(&[(-0.05, 0.0), (0.05, 0.0), (0.045, 1.04), (-0.045, 1.04)]), z * 3.0, bone.shade(0.06));
    });
}

/// A chain from `a` to `b`; every second link is seen from its edge.
pub fn chain(d: &mut Desk, a: Vec2, b: Vec2, size: f32, z: f32, paint: Paint) {
    let way = b - a;
    let n = (way.length() / (size * 0.74)).round().clamp(1.0, 60.0) as usize;
    let turn = way.y.atan2(way.x);
    for i in 0..n {
        let at = a + way * ((i as f32 + 0.5) / n as f32);
        d.on(lay(at.x, at.y).turn(turn).size(size).z(z), |d| {
            if i % 2 == 0 {
                let l = poly(&[(-0.54, 0.0), (-0.30, -0.30), (0.30, -0.30), (0.54, 0.0), (0.30, 0.30), (-0.30, 0.30)]);
                let hole = poly(&[(-0.30, 0.0), (-0.16, -0.13), (0.16, -0.13), (0.30, 0.0), (0.16, 0.13), (-0.16, 0.13)]);
                d.lay_open(&l, &[hole], 0.0, paint);
            } else {
                d.lay(&poly(&[(-0.52, -0.09), (0.52, -0.09), (0.52, 0.09), (-0.52, 0.09)]), 0.02, paint.shade(0.12));
            }
        });
    }
}

/// A rope that sags by `sag` between two points.
pub fn rope(a: Vec2, b: Vec2, sag: f32, w: f32) -> Line {
    let l: Line = (0..=8).map(|i| {
        let t = i as f32 / 8.0;
        a + (b - a) * t - vec2(0.0, sag * 4.0 * t * (1.0 - t))
    }).collect();
    strip(&l, w, w)
}

/// A beam from `a` to `b`, `w` thick, split at its ends, lighter where the light falls on it.
pub fn beam(d: &mut Desk, a: Vec2, b: Vec2, w: f32, z: f32, wood: Paint, rng: &mut Rng) {
    let way = (b - a).normalized();
    let side = vec2(-way.y, way.x) * (w * 0.5);
    let wood = wood.of(if way.x.abs() > way.y.abs() { Stuff::Strips } else { Stuff::Bark });
    let mut end = |p: Vec2, out: Vec2| -> Line { vec![p + out * (w * rng.range(0.0, 0.35)) - side * 0.35, p + out * (w * rng.range(-0.25, 0.1)) + side * 0.2] };
    let (mut far, near) = (end(b, way), end(a, -way));
    let mut l = vec![a - side, b - side];
    l.append(&mut far);
    l.extend([b + side, a + side]);
    l.extend(near.into_iter().rev());
    d.lay(&l, z, wood);
    // Which of its two halves looks up?
    let up = if side.y + side.x * -0.4 > 0.0 { side } else { -side };
    let (p, q) = (a + way * (w * 0.3), b - way * (w * 0.3));
    d.lay(&[p + up * 0.05, q + up * 0.12, q + up * 0.80, p + up * 0.72], z + d.thick, wood.shade(0.15));
}

pub fn nails(d: &mut Desk, at: &[(f32, f32)], r: f32, z: f32, iron: Paint) {
    for (x, y) in at {
        d.on(lay(*x, *y).z(z), |d| {
            d.lay(&disc(r, 5), 0.0, iron.shade(0.25));
        });
    }
}

/// Torn cloth that hangs down from the place, with folds, holes and a sign: a blade under two horns.
pub fn banner(d: &mut Desk, place: Lay, w: f32, h: f32, cloth: Paint, sign: Option<Paint>, rng: &mut Rng) {
    d.on(place, |d| {
        let (a, z) = (w * 0.5, d.thick);
        let mut l = poly(&[(a, -h * rng.range(0.55, 0.8)), (a, 0.0), (-a, 0.0), (-a * 0.96, -h * rng.range(0.6, 0.85))]);
        let n = 5;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            // Longest in the middle, every shred with a slit beside it.
            let long = h * (0.80 + 0.20 * (t * PI).sin()) * rng.range(0.82, 1.0);
            l.push(vec2(lerp(-a, a, t - 0.05), -long));
            if i + 1 < n {
                l.push(vec2(lerp(-a, a, (i as f32 + 1.0) / n as f32), -h * rng.range(0.52, 0.76)));
            }
        }
        let hole = |x: f32, y: f32, s: f32| poly(&[(x - 0.05 * s, y), (x + 0.02 * s, y - 0.16 * s), (x + 0.06 * s, y + 0.02 * s), (x + 0.01 * s, y + 0.10 * s)]);
        d.lay_open(&l, &[hole(a * 0.45, -h * 0.40, w), hole(-a * 0.55, -h * 0.24, w * 0.7)], 0.0, cloth);
        let inner = inset(&l, d.edge * 1.4);
        for (i, x) in [-0.62f32, 0.16].into_iter().enumerate() {
            let fold = part(&part(&inner, vec2(a * x, 0.0), vec2(1.0, 0.04)), vec2(a * (x + 0.26), 0.0), vec2(-1.0, 0.06));
            d.lay(&fold, z * (1.0 + 0.4 * i as f32), cloth.shade(-0.24).tilt(0.5, 0.0));
        }
        d.lay(&poly(&[(-a * 1.04, -h * 0.05), (a * 1.04, -h * 0.05), (a * 1.04, 0.0), (-a * 1.04, 0.0)]), z * 2.0, cloth.shade(-0.35));
        if let Some(s) = sign {
            // An eye with blades above it, the same that looks out of the gate.
            d.on(lay(0.0, -h * 0.38).size(w * 0.33).z(z * 2.6), |d| {
                let lid = poly(&[(-1.0, 0.04), (-0.48, -0.32), (0.10, -0.44), (0.60, -0.28), (1.0, 0.04), (0.50, 0.32), (-0.08, 0.42), (-0.58, 0.28)]);
                d.lay_open(&lid, &[poly(&[(0.0, -0.34), (0.15, 0.0), (0.0, 0.34), (-0.15, 0.0)])], 0.0, s);
                for (x, y, tip) in [(-0.62f32, 0.38f32, -0.98f32), (0.0, 0.52, 0.0), (0.62, 0.42, 0.98)] {
                    d.lay(&poly(&[(x - 0.13, y), (x + 0.13, y), (tip, y + if x == 0.0 { 0.80 } else { 0.50 })]), 0.0, s);
                }
            });
        }
    });
}

/// Blocks of stone, row by row, wherever the shape has room for them.
pub fn blocks(d: &mut Desk, l: &[Vec2], high: f32, z: f32, paint: Paint, often: f32, rng: &mut Rng) {
    let (lo, hi) = bounds(l);
    let rows = ((hi.y - lo.y) / high).floor().clamp(0.0, 60.0) as usize;
    let gap = d.edge * 0.8;
    for r in 0..rows {
        let y = lo.y + r as f32 * high;
        let mut x = lo.x - high * rng.range(0.0, 1.2);
        for _ in 0..80 {
            let w = high * rng.range(1.0, 2.3);
            if x > hi.x {
                break;
            }
            let c = [vec2(x + gap, y + gap), vec2(x + w - gap, y + gap), vec2(x + w - gap, y + high - gap), vec2(x + gap, y + high - gap)];
            if rng.chance(often) && c.iter().all(|p| holds(l, *p)) && holds(l, (c[0] + c[2]) * 0.5) {
                block(d, c, z, paint, rng);
            }
            x += w;
        }
    }
}

/// One block; some have lost a corner.
pub fn block(d: &mut Desk, c: [Vec2; 4], z: f32, paint: Paint, rng: &mut Rng) {
    let mut l = c.to_vec();
    if rng.chance(0.35) {
        let i = rng.below(4);
        let (a, b) = (c[(i + 3) % 4] - c[i], c[(i + 1) % 4] - c[i]);
        l[i] = c[i] + b * rng.range(0.15, 0.4);
        l.insert(i, c[i] + a * rng.range(0.2, 0.5));
    }
    d.lay(&l, z + d.thick * rng.range(0.0, 0.6), paint.shade(rng.range(-0.20, 0.13)).tilt(rng.signed() * 0.25, rng.signed() * 0.25));
}

/// A web in a corner, between two directions, `r` metres long. Its threads are strips of tissue.
pub fn web(d: &mut Desk, at: Vec2, r: f32, dirs: [f32; 2], z: f32, paint: Paint, rng: &mut Rng) {
    let spokes: Line = (0..5).map(|i| Vec2::angled(lerp(dirs[0], dirs[1], i as f32 / 4.0)) * (r * rng.range(0.82, 1.1))).collect();
    for s in &spokes {
        d.lay(&strip(&[at, at + *s], 0.026, 0.016), z, paint);
    }
    for k in 1..5 {
        let t = k as f32 / 4.4;
        let mut l = Line::new();
        for (i, s) in spokes.iter().enumerate() {
            l.push(at + *s * t);
            if let Some(next) = spokes.get(i + 1) {
                l.push(at + (*s + *next) * (0.5 * t * 0.88));
            }
        }
        d.lay(&strip(&l, 0.020, 0.020), z + d.thick, paint);
    }
}

/// A round shield with a boss, one unit in radius, hacked by an axe.
pub fn shield(d: &mut Desk, place: Lay, face: Paint, iron: Paint, rng: &mut Rng) {
    d.on(place, |d| {
        let z = d.thick;
        let cut = rng.range(0.3, 1.2);
        let mut l: Line = (0..14).map(|i| Vec2::angled(cut + 0.25 + i as f32 / 14.0 * (2.0 * PI - 0.4))).collect();
        l.push(Vec2::angled(cut) * 0.55);
        d.lay(&l, 0.0, iron);
        d.lay(&inset(&l, 0.14), z, face.tilt(-0.2, 0.1));
        d.lay(&part(&inset(&l, 0.14), Vec2::ZERO, vec2(1.0, -0.2)), z * 2.0, face.shade(-0.25).tilt(0.4, 0.0));
        for a in [0.0, 2.1, 4.2] {
            let v = Vec2::angled(cut + 0.8 + a);
            d.lay(&strip(&[v * 0.2, v * 0.92], 0.20, 0.10), z * 3.0, iron.shade(0.1));
        }
        d.lay(&disc(0.30, 7), z * 4.0, iron.shade(0.25));
        d.lay(&poly(&[(-0.10, -0.08), (0.12, -0.06), (0.02, 0.18)]), z * 5.0, iron.shade(0.5));
    });
}

/// A lantern on its ring, which is the place: it hangs 0.62 units down. The light sits at -0.36.
pub fn lantern(d: &mut Desk, place: Lay, iron: Paint, light: Paint) {
    d.on(place, |d| {
        let z = d.thick;
        d.lay(&poly(&[(-0.13, -0.54), (0.13, -0.54), (0.16, -0.24), (-0.16, -0.24)]), 0.0, light);
        d.lay(&poly(&[(0.0, -0.49), (0.05, -0.38), (0.0, -0.27), (-0.05, -0.38)]), z, light.shade(0.6));
        for x in [-0.145, -0.05, 0.05, 0.145] {
            d.lay(&strip(&[vec2(x * 0.9, -0.56), vec2(x * 1.08, -0.22)], 0.028, 0.028), z * 2.0, iron);
        }
        d.lay(&poly(&[(-0.18, -0.62), (0.18, -0.62), (0.15, -0.53), (-0.15, -0.53)]), z * 3.0, iron);
        d.lay(&poly(&[(-0.24, -0.26), (0.24, -0.26), (0.06, -0.10), (0.04, 0.0), (-0.04, 0.0), (-0.06, -0.10)]), z * 3.0, iron.shade(0.1));
    });
}

/// Works with a thinner sheet for a while: small things on a large sheet would be nothing but edge.
pub fn fine(d: &mut Desk, edge: f32, work: impl FnOnce(&mut Desk)) {
    let before = (d.edge, d.thick);
    (d.edge, d.thick) = (edge, edge * 1.5);
    work(d);
    (d.edge, d.thick) = before;
}

/// A ribbon along a line whose banks are never parallel; `wide` says how wide it is from its start (0) to
/// its end (1), `wild` how much that may be wrong.
pub fn ribbon(way: &[Vec2], wild: f32, rng: &mut Rng, wide: impl Fn(f32) -> f32) -> Line {
    let last = way.len().max(2) - 1;
    let mut left = Line::with_capacity(way.len() * 2);
    let mut right = Line::with_capacity(way.len());
    for (i, p) in way.iter().enumerate() {
        let along = way[(i + 1).min(last)] - way[i.saturating_sub(1)];
        let side = vec2(along.y, -along.x) / along.length().max(1e-4);
        let half = wide(i as f32 / last as f32) * 0.5;
        left.push(*p + side * (half * (1.0 + wild * rng.signed())));
        right.push(*p - side * (half * (1.0 + wild * rng.signed())));
    }
    right.reverse();
    left.extend(right);
    left
}

/// A dark shape close to the eye: one great claw of rock, others that lean on it, and stones below.
/// Its foot is far below the picture. `lean` pushes all tips to one side.
pub fn claws(k: &Inks, i: usize, lean: f32, rng: &mut Rng) -> Item {
    let mut d = Desk::new(0.02);
    let foot = poly(&[(2.3, -3.0), (1.55, -1.55), (0.95, -0.85), (0.15, -0.55), (-0.75, -0.70), (-1.40, -1.25), (-2.1, -3.0)]);
    d.lay(&broken(&foot, 0.8, 0.09, rng), 0.0, k.black.shade(0.02));
    let group = [(0.15, 0.85, 0.66, 0.35), (-0.62, 0.30, 0.58, -0.30), (0.95, -0.05, 0.52, 0.45), (-1.25, -0.40, 0.44, -0.40)];
    for (n, (x, top, wide, tip)) in group.into_iter().enumerate().take(2 + i % 3) {
        let l = needle(wide, (top + 1.4) * rng.range(0.86, 1.0), tip + lean, 1.6, rng);
        d.on(lay(x, -1.4).z([-0.06, 0.06, 0.10, 0.05][n]), |d| {
            d.lay(&l, 0.0, k.black.shade(0.05 * n as f32));
        });
    }
    Item::new(d, 1.6)
}

/// A flat stone table under something; used by those who need a base of rock.
pub fn ledge(d: &mut Desk, w: f32, h: f32, z: f32, paint: Paint, rng: &mut Rng) {
    let l = broken(&slab(w, h), (h * 0.7).max(w / 12.0), h * 0.08, rng);
    rock(d, &l, z, paint, 2, rng);
}

/// The rock on which something heavy stands, `w` metres wide. Level ground hides it; beside a steep way it
/// fills the gap under the lower side.
pub fn footing(d: &mut Desk, w: f32, paint: Paint, rng: &mut Rng) {
    let (h, deep) = (w * 0.5, 0.6 + 0.28 * w);
    let l = poly(&[(-h * 1.05, -deep), (h * 1.05, -deep), (h, -deep * 0.4), (h * 0.96, 0.0), (h * 0.45, 0.10), (-h * 0.1, 0.02), (-h * 0.55, 0.11), (-h * 0.95, -0.02), (-h * 1.02, -deep * 0.4)]);
    rock(d, &broken(&l, (w * 0.12).max(0.3), 0.05, rng), -0.10, paint, 2, rng);
}
