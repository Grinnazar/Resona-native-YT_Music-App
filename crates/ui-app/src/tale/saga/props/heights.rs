//! Inside the mountain and on top of it: caves and mines, ash and lava, ruins, the summit; and what
//! may wait up there.

mod ash;
mod cave;
mod hall;
mod ruins;
mod shapes;
mod summit;
mod way;

use super::Kit;
#[cfg(feature = "workbench")]
use super::Item;
use crate::progress_bar::scene::rng::Rng;
use crate::tale::saga::air::Hues;
use crate::tale::saga::land::{Country, Site};
#[cfg(feature = "workbench")]
use crate::tale::saga::puppet::Body;

pub use hall::{bell, gate, hoard, temple};
pub use ruins::{brazier, throne};
pub use summit::{old_tree, remains, stone};
pub use way::{cart, crystals, mouth, ore, rails};

pub fn kit(c: &Country, hues: &Hues, rng: &mut Rng) -> Kit {
    match c.site {
        Site::Cave => cave::kit(hues, rng),
        Site::Ash => ash::kit(hues, rng),
        Site::Ruins => ruins::kit(c.season, hues, rng),
        _ => summit::kit(c.season, hues, rng),
    }
}

/// For the workbench: any of these by its name.
#[cfg(feature = "workbench")]
pub fn show(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Item> {
    Some(match name {
        "mouth" => mouth(hues, rng, false),
        "mouthout" => mouth(hues, rng, true),
        "ore0" => ore(hues, rng, 0),
        "ore1" => ore(hues, rng, 1),
        "ore2" => ore(hues, rng, 2),
        "ore3" => ore(hues, rng, 3),
        "rails" => rails(hues, rng),
        "hoard" => hoard(hues, rng),
        "throne" => throne(hues, rng),
        "stone" => stone(hues, rng),
        "temple" => temple(hues, rng),
        "oldtree" => old_tree(hues, rng),
        "remains" => remains(hues, rng),
        "brazier" => brazier(hues, rng),
        "crystals" => crystals(hues, rng),
        _ => return None,
    })
}

#[cfg(feature = "workbench")]
pub fn show_body(name: &str, hues: &Hues, rng: &mut Rng) -> Option<Body> {
    Some(match name {
        "cart" => cart(hues, rng),
        "gate" => gate(hues, rng),
        "bell" => bell(hues, rng),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tale::saga::air::Scheme;
    use crate::tale::saga::land::Season;
    use crate::tale::saga::paper::Model;
    use crate::tale::saga::props::Item;
    use crate::tale::saga::puppet::Body;

    const SCHEMES: [Scheme; 9] = [Scheme::Ember, Scheme::Blood, Scheme::Violet, Scheme::Rust, Scheme::Frost, Scheme::Gilded, Scheme::Wild, Scheme::Moss, Scheme::Bone];
    const SEASONS: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];

    /// The smallest and the largest value of all corners in one direction (0: x, 1: y, 2: z).
    fn span(m: &Model, way: usize) -> (f32, f32) {
        m.corners.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| (lo.min(c.at[way]), hi.max(c.at[way])))
    }

    /// A model is whole, has no broken number in it and not more than `most` corners.
    fn check(name: &str, m: &Model, most: usize) {
        assert!(!m.triangles.is_empty() && m.triangles.len() % 3 == 0, "{name} is empty");
        assert!(m.triangles.iter().all(|t| (*t as usize) < m.corners.len()), "{name} wants corners it does not have");
        assert!(m.reach.is_finite() && m.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite())), "{name} is not finite");
        assert!(m.corners.len() <= most, "{name} has {} corners, {most} are allowed", m.corners.len());
    }

    /// Cuts all four sites in every scheme and season.
    fn every_kit(mut look: impl FnMut(&Country, &Kit)) {
        for (i, scheme) in SCHEMES.into_iter().enumerate() {
            for (j, season) in SEASONS.into_iter().enumerate() {
                for site in [Site::Cave, Site::Ash, Site::Ruins, Site::Summit] {
                    let c = Country { site, season, scheme, slope: 0.1 };
                    let mut rng = Rng::new(0.1 + 0.2 * j as f32, i as u32);
                    look(&c, &kit(&c, &scheme.hues(), &mut rng));
                }
            }
        }
    }

    type Piece = fn(&Hues, &mut Rng) -> Item;

    /// Everything the story puts somewhere, with its width and height in metres.
    const PIECES: [(&str, Piece, f32, f32); 15] = [
        ("mouth", |h, r| mouth(h, r, false), 9.0, 13.0),
        ("mouth out", |h, r| mouth(h, r, true), 9.0, 13.0),
        ("whole ore", |h, r| ore(h, r, 0), 1.6, 1.3),
        ("cracked ore", |h, r| ore(h, r, 1), 1.6, 1.3),
        ("half the ore", |h, r| ore(h, r, 2), 1.6, 1.2),
        ("rubble of ore", |h, r| ore(h, r, 3), 1.6, 0.5),
        ("rails", rails, 4.0, 0.1),
        ("hoard", hoard, 5.0, 1.9),
        ("throne", throne, 2.0, 3.0),
        ("stone", stone, 1.3, 0.7),
        ("temple", temple, 8.0, 9.0),
        ("old tree", old_tree, 4.4, 5.0),
        ("remains", remains, 3.0, 2.4),
        ("brazier", brazier, 1.1, 1.3),
        ("crystals", crystals, 1.8, 2.0),
    ];

    #[test]
    fn everything_beside_the_road_stays_inside_its_budget() {
        every_kit(|c, kit| {
            for (name, list, least, most) in [("near", &kit.near, 6, 6000), ("side", &kit.side, 4, 1600), ("hill", &kit.hill, 3, 700), ("front", &kit.front, 2, 700), ("above", &kit.above, 0, 2600), ("roof", &kit.roof, 0, 6000)] {
                assert!(list.len() >= least, "{:?} has only {} things for {name}", c.site, list.len());
                for (i, item) in list.iter().enumerate() {
                    check(&format!("{:?} {name} {i}", c.site), &item.model, most);
                }
            }
            for (row, list) in kit.wall.iter().enumerate() {
                for (i, item) in list.iter().enumerate() {
                    check(&format!("{:?} wall {row} {i}", c.site), &item.model, 6000);
                }
            }
        });
    }

    #[test]
    fn no_sky_is_seen_in_a_cave_and_much_of_it_on_the_summit() {
        every_kit(|c, kit| match c.site {
            Site::Cave => {
                assert!(kit.wall.iter().all(|row| !row.is_empty()) && !kit.roof.is_empty());
                for item in kit.wall.iter().flatten() {
                    // The next piece begins at 92 percent of the width.
                    let ((left, right), (low, high)) = (span(&item.model, 0), span(&item.model, 1));
                    assert!(high >= 9.0 && low <= -3.0 && left <= -item.half && right >= item.half, "a wall is open: {left} {right} {low} {high}");
                }
                for item in &kit.roof {
                    let (low, high) = span(&item.model, 1);
                    assert!(high >= 7.0 && low >= -0.85, "the roof reaches from {low} to {high}");
                }
            }
            Site::Summit => {
                assert!(kit.wall.iter().all(|row| row.is_empty()) && kit.roof.is_empty());
                assert!(kit.near.iter().all(|i| span(&i.model, 1).1 <= 3.5));
            }
            _ => assert!(kit.roof.is_empty()),
        });
    }

    #[test]
    fn what_hangs_down_leaves_the_picture_above_and_never_touches_him() {
        every_kit(|_, kit| {
            for item in &kit.above {
                let (low, high) = span(&item.model, 1);
                assert!(high >= 2.9 && low >= -2.6, "it hangs from {high} to {low}");
            }
        });
    }

    #[test]
    fn what_stands_on_a_hill_reaches_deep_into_it() {
        every_kit(|c, kit| {
            for (i, item) in kit.hill.iter().enumerate() {
                // At its ends a hill falls away steeply, so a broad foot has to be a deep one.
                let wide = item.model.corners.iter().filter(|c| c.at[1] < 0.0).fold(0.0, |most: f32, c| most.max(c.at[0].abs()));
                let (low, _) = span(&item.model, 1);
                assert!(-low >= (wide * 8.0).min(4.0), "{:?} hill {i} is {wide} wide below the ground and {} deep", c.site, -low);
            }
        });
    }

    #[test]
    fn nothing_beside_a_steep_way_hangs_in_the_air() {
        every_kit(|c, kit| {
            // The steepest way the story has in these places.
            let steep = match c.site {
                Site::Cave => 0.2,
                Site::Ash => 0.3,
                _ => 0.45,
            };
            for (i, item) in kit.near.iter().enumerate() {
                let wide = item.model.corners.iter().filter(|c| c.at[1] < 0.1).fold(0.0, |most: f32, c| most.max(c.at[0].abs()));
                let (low, _) = span(&item.model, 1);
                // What grows at the edge of the road hides 0.2 m.
                assert!(0.2 - low >= steep * wide, "{:?} near {i} is {wide} wide at its foot and only {} deep", c.site, -low);
            }
        });
    }

    #[test]
    fn pieces_of_the_story_have_the_size_they_promise() {
        for (i, scheme) in SCHEMES.into_iter().enumerate() {
            let hues = scheme.hues();
            for (name, piece, wide, high) in PIECES {
                let item = piece(&hues, &mut Rng::new(0.37, i as u32));
                check(name, &item.model, 12000);
                let ((left, right), (_, top)) = (span(&item.model, 0), span(&item.model, 1));
                assert!(((right - left) / wide - 1.0).abs() < 0.25, "{name} is {} wide, not {wide}", right - left);
                assert!((top - high).abs() < 0.15 + 0.2 * high, "{name} is {top} high, not {high}");
            }
        }
    }

    #[test]
    fn what_turns_has_a_sheet_on_every_joint() {
        let bodies: [(&str, fn(&Hues, &mut Rng) -> Body, usize); 3] = [("cart", cart, 3), ("gate", gate, 5), ("bell", bell, 3)];
        for scheme in SCHEMES {
            for (name, piece, joints) in bodies {
                let body = piece(&scheme.hues(), &mut Rng::new(0.61, 3));
                assert_eq!(body.joints.len(), joints, "{name}");
                for sheet in &body.sheets {
                    check(name, &sheet.model, 12000);
                }
                assert!((0..joints).all(|j| body.sheets.iter().any(|s| s.joint == j)), "{name} has an empty joint");
                assert!(body.sheets.iter().map(|s| s.model.corners.len()).sum::<usize>() <= 12000, "{name} is too heavy");
            }
        }
    }
}
