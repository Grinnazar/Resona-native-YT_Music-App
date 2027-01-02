//! Where people live, work and fight: villages, fields, burnt homes, battlefields, graveyards, the
//! shore; and what they use: forges, camps, carts, houses that are being built.

mod arms;
mod battle;
mod camp;
mod fields;
mod forge;
mod graves;
mod odd;
mod parts;
mod plants;
mod shore;
mod stead;
mod travel;
mod village;

#[cfg(feature = "workbench")]
use std::sync::Arc;

#[cfg(any(test, feature = "workbench"))]
use super::Item;
use super::Kit;
pub use camp::{cage, campfire, cauldron, chest, grave, signpost, tent, timber};
pub use forge::{anvil, forge};
pub use odd::{amps, hut, wedding};
pub use stead::{home, house};
pub use travel::{boat, wagon, wreck};
use crate::progress_bar::scene::rng::Rng;
use crate::tale::saga::air::Hues;
#[cfg(any(test, feature = "workbench"))]
use crate::tale::saga::land::Season;
use crate::tale::saga::land::{Country, Site};
#[cfg(feature = "workbench")]
use crate::tale::saga::puppet::Body;

/// Everything that stands around where people live, work and fight. Each call cuts it anew, so that no
/// village looks like the last one.
pub fn kit(c: &Country, hues: &Hues, rng: &mut Rng) -> Kit {
    let i = parts::Inks::new(hues, c.season);
    match c.site {
        Site::Village => village::kit(&i, rng),
        Site::Field => fields::field(&i, rng),
        Site::Burnt => fields::burnt(&i, rng),
        Site::Battlefield => battle::kit(&i, rng),
        Site::Graves => graves::kit(&i, rng),
        Site::Shore => shore::kit(&i, rng),
        _ => super::wood(c, hues, rng),
    }
}

/// For the workbench: any of these by its name.
#[cfg(feature = "workbench")]
pub fn show(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Item> {
    if name.contains('.') {
        return show_kit(name, hues, rng);
    }
    show_one(name, hues, rng)
}

/// One thing of a kit, such as `near.Village.2` or `side.Shore.0.Winter`.
#[cfg(feature = "workbench")]
fn show_kit(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Item> {
    let mut p = name.split('.');
    let (row, site, n, season) = (p.next()?, p.next()?, p.next()?.parse::<usize>().ok()?, p.next().unwrap_or("Autumn"));
    let site = [Site::Village, Site::Field, Site::Burnt, Site::Battlefield, Site::Graves, Site::Shore].into_iter().find(|s| format!("{s:?}") == site)?;
    let season = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter].into_iter().find(|s| format!("{s:?}") == season)?;
    let k = kit(&Country { site, season, scheme: crate::tale::saga::air::Scheme::Rust, slope: 0.0 }, hues, rng);
    let [w0, w1, w2] = k.wall;
    let list = match row {
        "near" => k.near,
        "side" => k.side,
        "hill" => k.hill,
        "front" => k.front,
        "above" => k.above,
        "wall0" => w0,
        "wall1" => w1,
        _ => w2,
    };
    list.into_iter().nth(n).and_then(Arc::into_inner)
}

#[cfg(feature = "workbench")]
fn show_one(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Item> {
    Some(match name {
        "anvil" => anvil(hues, rng),
        "forge0" => forge(hues, rng, 0),
        "forge1" => forge(hues, rng, 1),
        "forge2" => forge(hues, rng, 2),
        "forge3" => forge(hues, rng, 3),
        "house0" => house(hues, rng, 0),
        "house1" => house(hues, rng, 1),
        "house2" => house(hues, rng, 2),
        "house3" => house(hues, rng, 3),
        "campfire" => campfire(hues, rng),
        "tent" => tent(hues, rng),
        "signpost" => signpost(hues, rng),
        "stump" => timber(hues, rng).into_iter().next()?,
        "tree" => timber(hues, rng).into_iter().nth(1)?,
        "home" => home(hues, rng, false),
        "burnthome" => home(hues, rng, true),
        "grave" => grave(hues, rng),
        "wreck" => wreck(hues, rng),
        "cage" => cage(hues, rng),
        "wagon" => wagon(hues, rng, false),
        "brokenwagon" => wagon(hues, rng, true),
        "hut" => hut(hues, rng),
        "cauldron" => cauldron(hues, rng),
        "boat" => boat(hues, rng),
        "wedding" => wedding(hues, rng),
        "amps" => amps(hues, rng),
        _ => return None,
    })
}

#[cfg(feature = "workbench")]
pub fn show_body(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Body> {
    Some(match name {
        "chest" => chest(hues, rng),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;
    use crate::tale::saga::paper::Model;

    const SITES: [Site; 6] = [Site::Village, Site::Field, Site::Burnt, Site::Battlefield, Site::Graves, Site::Shore];
    const SEASONS: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    const SCHEMES: [Scheme; 9] = [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone];

    /// What the renderer could not draw, or not fast enough.
    fn flaws(m: &Model, most: usize) -> Option<String> {
        let n = m.corners.len();
        if n == 0 || n > most {
            return Some(format!("{n} corners, allowed are {most}"));
        }
        if m.triangles.is_empty() || m.triangles.len() % 3 != 0 || m.triangles.iter().any(|t| *t as usize >= n) {
            return Some("broken triangles".into());
        }
        m.corners.iter().any(|c| c.at.iter().any(|v| !v.is_finite() || v.abs() > 40.0)).then(|| "a corner that is nowhere".into())
    }

    fn top(m: &Model) -> f32 {
        m.corners.iter().map(|c| c.at[1]).fold(f32::MIN, f32::max)
    }

    /// What is wrong with a kit: broken or too large things, too little to choose from, things beside the road
    /// or in front of it that would hide the hero.
    fn kit_flaws(k: &Kit) -> Vec<String> {
        let [w0, w1, w2] = &k.wall;
        // Every row with the most corners, the least things and the largest height it may have.
        let rows = [
            ("near", &k.near, 6000, 6, 40.0),
            ("side", &k.side, 1500, 4, 1.3),
            ("hill", &k.hill, 700, 3, 40.0),
            ("front", &k.front, 700, 2, 1.0),
            ("above", &k.above, 1500, 0, 40.0),
            ("wall", w0, 6000, 0, 40.0),
            ("wall", w1, 6000, 0, 40.0),
            ("wall", w2, 6000, 0, 40.0),
        ];
        let mut all = Vec::new();
        for (row, list, most, least, high) in rows {
            if list.len() < least {
                all.push(format!("only {} things for {row}", list.len()));
            }
            for (n, i) in list.iter().enumerate() {
                all.extend(flaws(&i.model, most).map(|f| format!("{row} {n}: {f}")));
                if top(&i.model) > high {
                    all.push(format!("{row} {n} is {:.2} m high", top(&i.model)));
                }
            }
        }
        all
    }

    fn pieces(hues: &Hues, rng: &mut Rng) -> Vec<(String, Item)> {
        let mut l: Vec<(String, Item)> = (0..4).map(|k| (format!("forge {k}"), forge(hues, rng, k))).collect();
        l.extend((0..4).map(|k| (format!("house {k}"), house(hues, rng, k))));
        for (name, cut) in [("anvil", anvil as fn(&Hues, &mut Rng) -> Item), ("campfire", campfire), ("tent", tent), ("signpost", signpost), ("grave", grave), ("wreck", wreck), ("cage", cage), ("hut", hut), ("cauldron", cauldron), ("boat", boat), ("wedding", wedding), ("amps", amps)] {
            l.push((name.into(), cut(hues, rng)));
        }
        for bad in [false, true] {
            l.push((format!("home {bad}"), home(hues, rng, bad)));
            l.push((format!("wagon {bad}"), wagon(hues, rng, bad)));
        }
        l.extend(timber(hues, rng).into_iter().map(|i| ("timber".into(), i)));
        l
    }

    #[test]
    fn every_kit_is_rich_sound_and_inside_its_budget_in_all_colours_and_seasons() {
        for (n, scheme) in SCHEMES.into_iter().enumerate() {
            for season in SEASONS {
                for site in SITES {
                    let k = kit(&Country { site, season, scheme, slope: 0.0 }, &scheme.hues(), &mut Rng::new(0.11 * n as f32 + 0.05, 7));
                    assert_eq!(kit_flaws(&k), Vec::<String>::new(), "{site:?} {season:?} {scheme:?}");
                }
            }
        }
    }

    #[test]
    fn every_piece_of_the_story_is_sound_and_inside_its_budget_in_all_colours() {
        for (n, scheme) in SCHEMES.into_iter().enumerate() {
            let (hues, mut rng) = (scheme.hues(), Rng::new(0.11 * n as f32 + 0.05, 3));
            for (name, i) in pieces(&hues, &mut rng) {
                assert_eq!(flaws(&i.model, 12_000), None, "{name} {scheme:?}");
            }
            for s in &chest(&hues, &mut rng).sheets {
                assert_eq!(flaws(&s.model, 3000), None, "chest {scheme:?}");
            }
        }
    }

    #[test]
    fn a_forge_stays_behind_the_smith_and_leaves_room_at_both_sides() {
        for (n, scheme) in SCHEMES.into_iter().enumerate() {
            for kind in 0..4 {
                let m = forge(&scheme.hues(), &mut Rng::new(0.11 * n as f32 + 0.05, 11), kind).model;
                let (wide, near) = m.corners.iter().fold((0.0f32, f32::MIN), |(w, z), c| (w.max(c.at[0].abs()), z.max(c.at[2])));
                assert!(wide <= 3.15 && near <= 0.0, "forge {kind} {scheme:?}: {wide:.2} m to one side, {near:.2} m to the front");
            }
        }
    }
}
