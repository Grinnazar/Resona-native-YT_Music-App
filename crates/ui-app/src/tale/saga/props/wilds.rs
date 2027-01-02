//! Wild country: woods, rivers, foothills, cliffs and snow; and what one needs to get across it.
//!
//! [`shapes`] knows how rock breaks and branches grow, the other files make things from that, and
//! this one says what stands where.

mod finds;
mod rocks;
mod shapes;
mod trees;
mod water;

use std::sync::Arc;

use egui::vec2;

use super::{Item, Kit};
use crate::progress_bar::scene::rng::Rng;
use crate::tale::saga::air::Hues;
use crate::tale::saga::land::{Country, Site};
use crate::tale::saga::paper::{Desk, Stuff, lay};

pub use finds::{arch, frozen, log, nest, plank, posts};
pub use rocks::{boulder, crag, slide, spikes};
pub use water::waterfall;

use rocks::Dress;
use shapes::{Tray, crooked};
use trees::Hanging;
use water::Gorge;

fn keep(items: Vec<Item>) -> Vec<Arc<Item>> {
    items.into_iter().map(Arc::new).collect()
}

/// A thing made by somebody who only knows how to glue on a desk.
fn made(edge: f32, half: f32, f: impl FnOnce(&mut Desk)) -> Item {
    let mut d = Desk::new(edge);
    f(&mut d);
    Item::new(d, half)
}

/// Everything that stands around in a country of this kind.
pub fn kit(c: &Country, hues: &Hues, rng: &mut Rng) -> Kit {
    let t = Tray::new(hues, c.season, c.site == Site::Snow);
    match c.site {
        Site::River => river(&t, rng),
        Site::Foothills => foothills(&t, rng),
        Site::Cliffs => cliffs(&t, rng, c.slope),
        Site::Snow => snow(&t, rng),
        _ => forest(&t, rng),
    }
}

/// What hangs from a branch with leaves: in winter only ice is left on it.
fn leaves(t: &Tray) -> Hanging {
    if t.winter { Hanging::Ice } else { Hanging::Leaves }
}

fn forest(t: &Tray, rng: &mut Rng) -> Kit {
    Kit {
        hill: keep(vec![trees::far_spruce(t, 3.2, 1.25, rng).often(1.4), trees::far_spruce(t, 2.4, 1.35, rng), trees::far_spruce(t, 3.8, 1.15, rng), finds::far_stones(t, 0.5, rng).often(0.3)]),
        near: keep(vec![
            trees::giant(t, false, rng).often(0.8),
            trees::giant(t, true, rng).often(0.4),
            trees::spruce(t, 6.6, 3.7, false, rng),
            trees::spruce(t, 7.6, 2.2, false, rng),
            trees::spruce(t, 4.4, 2.3, false, rng).often(0.8),
            trees::thorn_tree(t, 6.0, true, rng).often(0.8),
            trees::thorn_tree(t, 4.4, false, rng).often(0.6),
            trees::broad(t, 6.0, rng).often(0.9),
            trees::broad(t, 4.8, rng).often(0.8),
            trees::birch(t, 6.4, rng).often(0.8),
            trees::fallen(t, rng),
            rocks::menhir(t, 3.0, rng),
            trees::warning(t, 1.9, rng),
        ]),
        side: keep(vec![
            made(0.010, 0.75, |d| trees::fern(d, 0.95, 6, [t.needle[0], t.needle[1]], rng)).often(1.6).gap(0.9),
            made(0.010, 0.55, |d| trees::fern(d, 0.70, 6, [t.leaf[0], t.leaf[1]], rng)).often(1.2).gap(0.9),
            rocks::sprouts(t, rng).often(0.9),
            trees::roots(t, rng),
            trees::stump(t, rng),
            rocks::bones(t, rng).often(0.35),
            finds::tussock(t, 0.8, rng),
        ]),
        front: keep(vec![
            finds::front_grass(t, 0.75, rng),
            rocks::front_rocks(t, false, rng),
            made(0.010, 1.0, |d| front_fern(d, t, rng)).gap(5.0),
        ]),
        above: keep(vec![trees::hanging(t, Hanging::Needles, rng), trees::hanging(t, Hanging::Thorns, rng), trees::hanging(t, leaves(t), rng)]),
        ..Kit::default()
    }
}

/// A dark fern that grows from below the picture.
fn front_fern(d: &mut Desk, t: &Tray, rng: &mut Rng) {
    d.on(lay(0.0, -0.62), |d| trees::fern(d, 1.40, 4, [t.dark, t.dark.shade(0.10)], rng));
    let mut mound = vec![vec2(3.1, -2.8), vec2(2.1, -1.5)];
    mound.extend(crooked(vec2(1.3, -0.55), vec2(-1.3, -0.55), 7, 0.14, rng));
    mound.extend([vec2(-2.15, -1.44), vec2(-3.1, -2.8)]);
    d.lay(&mound, 0.20, t.dark.shade(-0.2).of(Stuff::Crumpled));
}

fn river(t: &Tray, rng: &mut Rng) -> Kit {
    Kit {
        hill: keep(vec![trees::far_spruce(t, 2.6, 1.1, rng), trees::far_spruce(t, 1.8, 0.9, rng), finds::far_stones(t, 0.6, rng)]),
        near: keep(vec![
            water::river_stones(t, rng).often(1.4),
            made(0.012, 0.85, |d| water::reeds(d, 2.3, 1.7, 17, [t.moss, t.needle[1], t.wood[2]], rng)).often(1.5).bend(0.18),
            trees::willow(t, 5.6, rng),
            trees::willow(t, 4.4, rng).often(0.7),
            water::jetty(t, rng),
            water::water_mill(t, rng),
            rocks::boulders(t, 1.6, 4, rng).often(0.8),
            trees::spruce(t, 5.4, 2.6, false, rng).often(0.6),
            trees::fallen(t, rng).often(0.35),
        ]),
        side: keep(vec![
            made(0.010, 0.55, |d| water::reeds(d, 1.05, 1.0, 12, [t.moss, t.needle[1], t.wood[2]], rng)).often(1.5).bend(0.14),
            water::driftwood(t, rng),
            rocks::boulders(t, 0.62, 5, rng).often(1.2),
            made(0.010, 0.6, |d| trees::fern(d, 0.7, 6, [t.needle[0], t.leaf[1]], rng)),
            rocks::bones(t, rng).often(0.35),
        ]),
        front: keep(vec![finds::front_grass(t, 0.85, rng).often(1.4), rocks::front_rocks(t, false, rng)]),
        above: keep(vec![trees::hanging(t, leaves(t), rng), trees::hanging(t, Hanging::Thorns, rng).often(0.5)]),
        wall: [
            keep(vec![water::canyon(t, 4.6, 8.2, Gorge::Plain, rng), water::canyon(t, 4.6, 8.2, Gorge::Fall, rng), water::canyon(t, 4.6, 8.2, Gorge::Den, rng)]),
            keep(vec![water::waves(t, 4.2, 1.55, false, rng), water::waves(t, 4.2, 1.55, true, rng)]),
            keep(vec![water::waves(t, 4.2, 0.72, false, rng), water::waves(t, 4.2, 0.72, false, rng), water::waves(t, 4.2, 0.72, true, rng)]),
        ],
        ..Kit::default()
    }
}

fn foothills(t: &Tray, rng: &mut Rng) -> Kit {
    Kit {
        hill: keep(vec![finds::far_stones(t, 0.55, rng), trees::bent_pine(t, 1.9, false, rng).often(0.7), trees::far_spruce(t, 1.9, 0.9, rng).often(0.8), finds::far_stones(t, 0.9, rng).often(0.5)]),
        near: keep(vec![
            rocks::boulders(t, 2.1, 5, rng),
            rocks::boulders(t, 1.3, 6, rng),
            rocks::cairn(t, 1.7, true, rng),
            trees::bent_pine(t, 4.6, true, rng).often(1.2),
            trees::bent_pine(t, 3.4, true, rng),
            finds::tower(t, rng),
            finds::palisade(t, rng),
            finds::gallows(t, rng),
            finds::thorn_bush(t, 2.0, rng),
            finds::columns(t, rng),
            trees::thorn_tree(t, 4.2, true, rng).often(0.5),
        ]),
        side: keep(vec![
            trees::brambles(t, 1.05, rng),
            finds::tussock(t, 0.75, rng).often(1.5),
            rocks::boulders(t, 0.62, 5, rng).often(1.2),
            rocks::shards(t, 0.8, rng).often(0.8),
            rocks::cairn(t, 0.72, false, rng),
            rocks::bones(t, rng),
        ]),
        front: keep(vec![finds::front_grass(t, 0.7, rng), rocks::front_rocks(t, false, rng)]),
        above: keep(vec![trees::hanging(t, Hanging::Thorns, rng).gap(26.0)]),
        ..Kit::default()
    }
}

fn cliffs(t: &Tray, rng: &mut Rng, slope: f32) -> Kit {
    // The steeper the road, the narrower the pieces, else the steps between them would be too high.
    let half = (4.4 - 4.0 * slope.abs()).clamp(2.6, 4.4);
    Kit {
        hill: keep(vec![finds::far_stones(t, 0.8, rng), trees::far_spruce(t, 1.8, 0.8, rng), trees::bent_pine(t, 1.6, false, rng)]),
        near: keep(vec![
            rocks::needles(t, 5.4, 2, rng),
            rocks::needles(t, 3.8, 1, rng),
            rocks::needles(t, 2.6, 2, rng).often(1.3),
            rocks::boulders(t, 1.8, 5, rng),
            trees::bent_pine(t, 3.6, true, rng).often(0.8),
            trees::thorn_tree(t, 3.6, true, rng).often(0.5),
            rocks::cairn(t, 1.5, true, rng).often(0.4),
            trees::warning(t, 1.7, rng).often(0.3),
        ]),
        side: keep(vec![
            rocks::shards(t, 0.95, rng).often(1.6),
            rocks::boulders(t, 0.60, 5, rng),
            rocks::bones(t, rng).often(0.6),
            finds::tussock(t, 0.7, rng),
            trees::brambles(t, 0.9, rng).often(0.6),
        ]),
        front: keep(vec![rocks::front_rocks(t, false, rng).often(1.6), finds::front_grass(t, 0.65, rng)]),
        above: keep(vec![rocks::overhang(t, rng).gap(16.0)]),
        wall: [
            keep(vec![rocks::cliff(t, half, 9.4, 0, Dress::Bare, rng), rocks::cliff(t, half, 8.2, 0, Dress::Pines, rng), rocks::cliff(t, half, 9.8, 0, Dress::Fall, rng), rocks::cliff(t, half, 7.2, 0, Dress::Nest, rng)]),
            keep(vec![rocks::cliff(t, half, 5.6, 1, Dress::Pines, rng), rocks::cliff(t, half, 6.4, 1, Dress::Ladder, rng), rocks::cliff(t, half, 5.0, 1, Dress::Den, rng), rocks::cliff(t, half, 6.0, 1, Dress::Fall, rng)]),
            keep(vec![rocks::cliff(t, half, 2.9, 2, Dress::Bare, rng), rocks::cliff(t, half, 3.4, 2, Dress::Pines, rng), rocks::cliff(t, half, 3.0, 2, Dress::Nest, rng)]),
        ],
        ..Kit::default()
    }
}

fn snow(t: &Tray, rng: &mut Rng) -> Kit {
    Kit {
        hill: keep(vec![trees::far_spruce(t, 2.8, 1.2, rng).often(1.3), trees::far_spruce(t, 1.9, 1.0, rng), trees::far_spruce(t, 3.4, 1.1, rng), made(0.022, 0.6, |d| rocks::crystals(d, t, 1.5, 3, rng)).often(0.5)]),
        near: keep(vec![
            trees::spruce(t, 6.4, 3.4, true, rng).often(1.2),
            trees::spruce(t, 7.4, 2.4, true, rng),
            trees::spruce(t, 4.0, 2.2, true, rng),
            made(0.018, 1.3, |d| rocks::crystals(d, t, 3.6, 7, rng)).gap(1.8).often(0.8).lamp(0.0, 1.4, 3.6, t.water[0].top.map(|c| c * 1.5)),
            rocks::frozen_wave(t, rng),
            finds::frozen_flags(t, rng),
            finds::hut(t, rng),
            rocks::ribs(t, rng),
            rocks::drift(t, 3.4, 1.1, rng).often(0.8),
            trees::thorn_tree(t, 4.8, true, rng).often(0.5),
        ]),
        side: keep(vec![
            rocks::drift(t, 1.8, 0.55, rng).often(1.6),
            rocks::sprouts(t, rng),
            rocks::shards(t, 0.8, rng).often(0.8),
            rocks::bones(t, rng).often(0.6),
            finds::tussock(t, 0.8, rng).often(0.8),
        ]),
        front: keep(vec![rocks::front_rocks(t, true, rng), finds::front_grass(t, 0.7, rng)]),
        above: keep(vec![trees::hanging(t, Hanging::Ice, rng)]),
        ..Kit::default()
    }
}

/// For the workbench: any of these by its name, or one thing of a kit, such as `Forest-Autumn-near-3`.
#[cfg(feature = "workbench")]
pub fn show(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Item> {
    Some(match name {
        "boulder" => boulder(hues, rng),
        "plank" => plank(hues, rng),
        "posts" => posts(hues, rng),
        "arch" => arch(hues, rng),
        "waterfall" => waterfall(hues, rng),
        "crag" => crag(hues, rng, false),
        "nest" => nest(hues, rng),
        "frozen" => frozen(hues, rng),
        "log" => log(hues, rng),
        "rockspikes" => spikes(hues, rng, false),
        "icespikes" => spikes(hues, rng, true),
        "slide0" => slide(hues, rng, false).into_iter().next()?,
        "slide1" => slide(hues, rng, false).into_iter().nth(1)?,
        "slide2" => slide(hues, rng, false).into_iter().nth(2)?,
        "slide3" => slide(hues, rng, false).into_iter().nth(3)?,
        "rocks0" => slide(hues, rng, true).into_iter().next()?,
        "rocks1" => slide(hues, rng, true).into_iter().nth(1)?,
        "rocks2" => slide(hues, rng, true).into_iter().nth(2)?,
        "rocks3" => slide(hues, rng, true).into_iter().nth(3)?,
        "overpass" => together([(0.0, arch(hues, rng))], 5.5, 5.2),
        "avalanche" => together(slide(hues, rng, false).into_iter().map(|i| (0.0, i)), 4.6, 0.0),
        "rockfall" => together(slide(hues, rng, true).into_iter().map(|i| (0.0, i)), 4.6, 0.0),
        "bridge" => {
            let mut parts = vec![(-4.6, posts(hues, rng)), (4.6, posts(hues, rng))];
            parts.extend((0..9).map(|i| (i as f32 - 4.0, plank(hues, rng))));
            together(parts, 5.0, 1.2)
        }
        _ => return from_kit(name, hues, rng),
    })
}

/// Several things that belong together, glued to one.
#[cfg(feature = "workbench")]
fn together(parts: impl IntoIterator<Item = (f32, Item)>, half: f32, up: f32) -> Item {
    let mut d = Desk::new(0.02);
    for (x, i) in parts {
        d.glue(&i.model, lay(x, up));
    }
    Item::new(d, half).sink(0.0)
}

#[cfg(feature = "workbench")]
fn from_kit(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Item> {
    use crate::tale::saga::air::Scheme;
    use crate::tale::saga::land::Season;
    let mut parts = name.split('-');
    let (site, season, list, number) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let site = [Site::Forest, Site::River, Site::Foothills, Site::Cliffs, Site::Snow].into_iter().find(|s| format!("{s:?}") == site)?;
    let season = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter].into_iter().find(|s| format!("{s:?}") == season)?;
    let kit = kit(&Country { site, season, scheme: Scheme::Rust, slope: 0.05 }, hues, rng);
    let [far, mid, close] = kit.wall;
    let list = match list {
        "hill" => kit.hill,
        "near" => kit.near,
        "side" => kit.side,
        "front" => kit.front,
        "above" => kit.above,
        "wall0" => far,
        "wall1" => mid,
        "wall2" => close,
        _ => return None,
    };
    Arc::into_inner(list.into_iter().nth(number.parse().ok()?)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;
    use crate::tale::saga::land::Season;
    use crate::tale::saga::paper::Model;

    const SITES: [Site; 5] = [Site::Forest, Site::River, Site::Foothills, Site::Cliffs, Site::Snow];
    const SEASONS: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    const SCHEMES: [Scheme; 9] = [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone];

    /// What the renderer could not draw, or not fast enough.
    fn flaw(m: &Model, most: usize) -> Option<String> {
        let n = m.corners.len();
        if n == 0 || n > most {
            return Some(format!("{n} corners, allowed are {most}"));
        }
        if m.triangles.is_empty() || !m.triangles.len().is_multiple_of(3) || m.triangles.iter().any(|t| *t as usize >= n) {
            return Some("broken triangles".into());
        }
        m.corners.iter().any(|c| c.at.iter().any(|v| !v.is_finite() || v.abs() > 40.0)).then(|| "a corner that is nowhere".into())
    }

    /// From where to where a model goes to the right, up and to the front.
    fn span(m: &Model) -> [[f32; 2]; 3] {
        let mut out = [[f32::MAX, f32::MIN]; 3];
        for c in &m.corners {
            for (s, v) in out.iter_mut().zip(c.at) {
                *s = [s[0].min(v), s[1].max(v)];
            }
        }
        out
    }

    /// Looks at every kit in all colours and seasons, on flat and on steep roads, and says what is wrong with it.
    fn kits(look: impl Fn(Site, &Kit) -> Vec<String>) -> Vec<String> {
        let mut all = Vec::new();
        for (n, scheme) in SCHEMES.into_iter().enumerate() {
            for season in SEASONS {
                for site in SITES {
                    let mut rng = Rng::new(0.11 * n as f32 + 0.04, 9);
                    let k = kit(&Country { site, season, scheme, slope: 0.06 * n as f32 }, &scheme.hues(), &mut rng);
                    all.extend(look(site, &k).into_iter().map(|f| format!("{site:?} {season:?} {scheme:?}: {f}")));
                }
            }
        }
        all
    }

    /// The set pieces, and how wide and how high (from, to) the story may count on them to be.
    fn pieces(hues: &Hues, rng: &mut Rng) -> Vec<(&'static str, Item, [f32; 2], [f32; 2])> {
        vec![
            ("boulder", boulder(hues, rng), [1.8, 2.1], [0.9, 1.1]),
            ("plank", plank(hues, rng), [1.0, 1.1], [0.9, 1.0]),
            ("posts", posts(hues, rng), [0.4, 1.0], [1.7, 1.9]),
            ("arch", arch(hues, rng), [11.0, 11.4], [0.3, 0.45]),
            ("waterfall", waterfall(hues, rng), [7.0, 7.6], [13.4, 15.0]),
            ("crag", crag(hues, rng, true), [6.0, 8.4], [8.9, 9.2]),
            ("nest", nest(hues, rng), [1.9, 2.6], [0.6, 1.0]),
            ("frozen", frozen(hues, rng), [1.4, 2.4], [2.3, 2.9]),
            ("log", log(hues, rng), [2.2, 2.6], [0.6, 0.9]),
            ("spikes of rock", spikes(hues, rng, false), [1.5, 2.2], [1.6, 2.0]),
            ("spikes of ice", spikes(hues, rng, true), [1.5, 2.2], [1.6, 2.0]),
        ]
    }

    #[test]
    fn every_country_has_enough_different_things() {
        let poor = kits(|site, k| {
            let walls = if matches!(site, Site::River | Site::Cliffs) { 3 } else { 0 };
            let rows = [("near", &k.near, 6), ("side", &k.side, 4), ("hill", &k.hill, 3), ("front", &k.front, 2), ("above", &k.above, 1)];
            let mut out: Vec<String> = rows.into_iter().filter(|(_, l, least)| l.len() < *least).map(|(row, ..)| format!("too little {row}")).collect();
            if k.wall.iter().filter(|l| !l.is_empty()).count() != walls {
                out.push(format!("not {walls} rows of walls"));
            }
            out
        });
        assert!(poor.is_empty(), "{poor:#?}");
    }

    #[test]
    fn all_things_of_a_kit_can_be_drawn_and_stay_inside_their_budget() {
        let bad = kits(|_, k| {
            let [far, mid, close] = &k.wall;
            let rows = [("near", &k.near, 6000), ("side", &k.side, 1500), ("hill", &k.hill, 700), ("front", &k.front, 700), ("above", &k.above, 1500), ("far wall", far, 6000), ("middle wall", mid, 6000), ("close wall", close, 6000)];
            rows.into_iter().flat_map(|(row, l, most)| l.iter().enumerate().filter_map(move |(n, i)| flaw(&i.model, most).map(|f| format!("{row} {n}: {f}")))).collect()
        });
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn what_stands_beside_or_in_front_of_the_road_hides_nobody() {
        let high = kits(|_, k| {
            [("side", &k.side, 1.3f32), ("front", &k.front, 1.0)]
                .into_iter()
                .flat_map(|(row, l, most)| l.iter().enumerate().map(move |(n, i)| (row, n, span(&i.model)[1][1], most)))
                .filter(|(_, _, top, most)| top > most)
                .map(|(row, n, top, _)| format!("{row} {n} is {top:.2} m high"))
                .collect()
        });
        assert!(high.is_empty(), "{high:#?}");
    }

    #[test]
    fn set_pieces_have_the_size_the_story_counts_on() {
        let mut bad = Vec::new();
        for (n, scheme) in SCHEMES.into_iter().enumerate() {
            for (name, item, wide, high) in pieces(&scheme.hues(), &mut Rng::new(0.11 * n as f32, 3)) {
                let [x, y, _] = span(&item.model);
                let (w, top) = (x[1] - x[0], y[1]);
                if w < wide[0] || w > wide[1] || top < high[0] || top > high[1] {
                    bad.push(format!("{scheme:?} {name}: {w:.2} m wide, {top:.2} m high"));
                }
                bad.extend(flaw(&item.model, 15_000).map(|f| format!("{scheme:?} {name}: {f}")));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn each_sheet_of_a_slide_is_lower_nearer_and_further_ahead_than_the_one_behind_it() {
        for (n, scheme) in SCHEMES.into_iter().enumerate() {
            for rocky in [false, true] {
                let sheets = slide(&scheme.hues(), &mut Rng::new(0.11 * n as f32, 3), rocky);
                assert!(sheets.iter().all(|i| flaw(&i.model, 12_000).is_none()), "{scheme:?} {rocky}");
                for pair in sheets.windows(2) {
                    let ([ahead, high, near], [ahead2, high2, near2]) = (span(&pair[0].model), span(&pair[1].model));
                    assert!(high2[1] < high[1] && near2[0] > near[0] && ahead2[1] > ahead[1], "{scheme:?} {rocky}");
                }
            }
        }
    }
}
