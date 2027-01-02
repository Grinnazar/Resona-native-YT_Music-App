//! Who is who: the kinds of hero with everything they can win, and the people on the road.

use super::arms::Arm;
use super::dress::{Beard, Boots, Cape, Chest, Dress, Dyes, Head, Legs, Motif, Pads, Skirt, Sleeves};
use super::paper::{hex, shade};
use crate::progress_bar::scene::rng::{Rgb, Rng};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    /// Sword and shield, or one very large sword.
    Knight,
    /// Two axes, or one that is too heavy for everybody else.
    Berserker,
    /// Two daggers.
    Assassin,
    Fire,
    Ice,
    Storm,
    /// Bow and arrows.
    Ranger,
}

pub const CLASSES: [Class; 7] = [Class::Knight, Class::Berserker, Class::Assassin, Class::Fire, Class::Ice, Class::Storm, Class::Ranger];

impl Class {
    pub fn casts(self) -> bool {
        matches!(self, Class::Fire | Class::Ice | Class::Storm)
    }
}

/// Things he can win.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Boots,
    Legs,
    Sleeves,
    Chest,
    Pads,
    Head,
    Cape,
    Weapon,
}

/// How good each of his things is, from nothing to the best.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gear {
    pub boots: u8,
    pub legs: u8,
    pub sleeves: u8,
    pub chest: u8,
    pub pads: u8,
    pub head: u8,
    pub cape: u8,
    pub weapon: u8,
}

impl Gear {
    pub fn slot(&mut self, s: Slot) -> &mut u8 {
        match s {
            Slot::Boots => &mut self.boots,
            Slot::Legs => &mut self.legs,
            Slot::Sleeves => &mut self.sleeves,
            Slot::Chest => &mut self.chest,
            Slot::Pads => &mut self.pads,
            Slot::Head => &mut self.head,
            Slot::Cape => &mut self.cape,
            Slot::Weapon => &mut self.weapon,
        }
    }

    #[cfg(feature = "workbench")]
    pub const fn all(v: u8) -> Self {
        Self { boots: v, legs: v, sleeves: v, chest: v, pads: v, head: v, cape: v, weapon: v }
    }
}

/// Who he is for the length of a song.
#[derive(Debug, Clone, Copy)]
pub struct Hero {
    pub class: Class,
    /// What he had on when he had nothing, and what he looks like in his best armour.
    first: Dress,
    best: Dress,
    /// One weapon in both hands.
    pub great: bool,
    pub size: f32,
}

fn pick<T: Copy>(rng: &mut Rng, list: &[T]) -> T {
    list[rng.below(list.len())]
}

/// Dark enough to stand out against paper mountains, with one bright trim.
fn dyes(class: Class, rng: &mut Rng) -> Dyes {
    // cloth, second cloth, leather, metal, trim, gem
    let sets: &[[u32; 6]] = match class {
        Class::Knight => &[
            [0x2B3A5E, 0x23262F, 0x4A3226, 0x9AA3B2, 0xE0B24C, 0x59C8FF],
            [0x7A1A20, 0x26222A, 0x3A2620, 0x4C4F5C, 0xC9CDD6, 0xFF5A2A],
            [0x1F5B5E, 0x2A2A2C, 0x503626, 0xB9905A, 0xF3E3B4, 0x7CFFC8],
            [0xD9D2C4, 0x3A3E4C, 0x5A4030, 0xC9CED8, 0xD6A23E, 0xFFD24A],
        ],
        Class::Berserker => &[
            [0x5A2A22, 0x2E2624, 0x4E3122, 0x6E727C, 0xE6D8B8, 0xFF4A24],
            [0x34414A, 0x24282C, 0x3C2A22, 0x8A8F9A, 0xE9DFC6, 0x7CD4FF],
            [0x4E4A2A, 0x2A2A22, 0x5A3A24, 0x5C5A58, 0xD8B878, 0xB6FF4A],
        ],
        Class::Assassin => &[
            [0x23202E, 0x1C1A22, 0x33262A, 0x7C828E, 0xA9B2C4, 0x8CFF5A],
            [0x3A1420, 0x1E181E, 0x2C1E20, 0x5E626E, 0xE2C9A0, 0xFF3A5A],
            [0x1C2E34, 0x181E22, 0x2A2826, 0x8C96A2, 0x7FD0C8, 0x5AF0FF],
        ],
        Class::Fire => &[
            [0x6E1A16, 0x2A1A1C, 0x3A2018, 0x6A5248, 0xF29A32, 0xFF8A1E],
            [0x2A2024, 0x5A1814, 0x34201A, 0x8A6A4A, 0xFFB648, 0xFF6A1A],
        ],
        Class::Ice => &[
            [0x23407A, 0x1C2A4C, 0x2E3242, 0xA8B8CE, 0xE8F2FF, 0x7FE4FF],
            [0xDCE6F2, 0x2A4A78, 0x3A4256, 0x7E94B2, 0x6FA8E8, 0x5AD0FF],
        ],
        Class::Storm => &[
            [0x35265E, 0x201A38, 0x2A2434, 0x9A9CB4, 0xD8C8FF, 0xC79AFF],
            [0x2A3038, 0x1C2026, 0x34302C, 0xB0A46A, 0xFFE27A, 0xFFF07A],
        ],
        Class::Ranger => &[
            [0x2E5236, 0x2C2A22, 0x5A3C26, 0x8C8A80, 0xD9A25A, 0xFFD85A],
            [0x5A4A26, 0x2E2820, 0x4A3222, 0x7A7C80, 0xE8D8A8, 0xFF9A3A],
            [0x24484E, 0x22282A, 0x4E3828, 0x9AA2A8, 0xC9E0D0, 0x8AFFD0],
        ],
    };
    let c = pick(rng, sets).map(hex);
    Dyes {
        skin: hex(pick(rng, &[0xE2B08A, 0xD29A70, 0xB87C54, 0x8E5A3C, 0xEBC3A2])),
        hair: hex(pick(rng, &[0x2A1E1C, 0x4A2E20, 0x7A3A1E, 0xB98A4E, 0x1C1A20, 0x8C8A88])),
        cloth: c[0],
        cloth2: c[1],
        leather: c[2],
        metal: c[3],
        trim: c[4],
        gem: c[5],
        scarf: hex(0xD0202C),
    }
}

impl Hero {
    pub fn new(class: Class, rng: &mut Rng) -> Self {
        let d = dyes(class, rng);
        let motif = pick(rng, &[Motif::Spike, Motif::Wing, Motif::Horn, Motif::Skull, Motif::Thorn, Motif::Flame]);
        let hair = pick(rng, &[Head::Hair, Head::Hair, Head::Long, Head::Crest, Head::Bald]);
        let beard = pick(rng, &[Beard::None, Beard::None, Beard::Stubble, Beard::Full]);
        let great = rng.chance(0.45);
        let seed = rng.unit();
        // Everything he owns at the beginning has lost its colour.
        let poor = Dyes { cloth: hex(pick(rng, &[0x8A7A66, 0x74705E, 0x7C6654])), cloth2: hex(pick(rng, &[0x4E4640, 0x453E46, 0x54493A])), leather: hex(0x5E4430), ..d };
        let first = Dress { dyes: poor, motif, head: if hair == Head::Bald && beard == Beard::None { Head::Hair } else { hair }, beard, scarf: true, seed, sleeves: Sleeves::Wraps, ..Dress::default() };
        let best = match class {
            Class::Knight => Dress {
                head: pick(rng, &[Head::Helm, Head::Visor, Head::Horned]),
                chest: Chest::Plate,
                pads: Pads::Great,
                sleeves: Sleeves::Gauntlet,
                legs: Legs::Plate,
                boots: Boots::Greaves,
                skirt: Skirt::Tassets,
                cape: pick(rng, &[Cape::Long, Cape::Torn]),
                weapon: if great { Arm::Great(3) } else { Arm::Sword(3) },
                off: if great { Arm::None } else { Arm::Shield(3) },
                ..first
            },
            Class::Berserker => Dress {
                head: pick(rng, &[Head::Skull, Head::Horned]),
                chest: pick(rng, &[Chest::Fur, Chest::Bare]),
                pads: pick(rng, &[Pads::Fur, Pads::Great]),
                sleeves: Sleeves::Bracer,
                legs: Legs::Leather,
                boots: Boots::Fur,
                skirt: Skirt::Strips,
                cape: Cape::Fur,
                weapon: if great { Arm::GreatAxe(3) } else { Arm::Axe(3) },
                off: if great { Arm::None } else { Arm::Axe(3) },
                broad: 1.14,
                ..first
            },
            Class::Assassin => Dress {
                head: Head::Shade,
                chest: Chest::Leather,
                pads: pick(rng, &[Pads::Leather, Pads::Feather]),
                sleeves: Sleeves::Bracer,
                legs: Legs::Leather,
                boots: Boots::High,
                skirt: Skirt::Strips,
                cape: pick(rng, &[Cape::Torn, Cape::Feather]),
                weapon: Arm::Dagger(3),
                off: Arm::Dagger(3),
                mask: true,
                broad: 0.93,
                ..first
            },
            Class::Fire | Class::Ice | Class::Storm => Dress {
                head: pick(rng, &[Head::Hat, Head::Shade, Head::Hood]),
                chest: Chest::Robe,
                pads: pick(rng, &[Pads::Plate, Pads::Feather]),
                sleeves: Sleeves::Wide,
                legs: Legs::Cloth,
                boots: Boots::High,
                skirt: Skirt::Robe,
                cape: pick(rng, &[Cape::Long, Cape::Torn]),
                weapon: Arm::Staff(3),
                broad: 0.95,
                ..first
            },
            Class::Ranger => Dress {
                head: Head::Hood,
                chest: Chest::Leather,
                pads: pick(rng, &[Pads::Feather, Pads::Leather]),
                sleeves: Sleeves::Bracer,
                legs: Legs::Leather,
                boots: Boots::High,
                skirt: Skirt::Coat,
                cape: pick(rng, &[Cape::Feather, Cape::Short]),
                weapon: Arm::Bow(3),
                broad: 0.97,
                ..first
            },
        };
        let mut best = Dress { dyes: d, ..best };
        if matches!(best.head, Head::Hat | Head::Skull) {
            best.mask = false;
        }
        Self { class, first, best, great, size: rng.range(0.98, 1.04) }
    }

    /// What he looks like with all of this.
    pub fn dress(&self, g: &Gear) -> Dress {
        let (a, b) = (&self.first, &self.best);
        let mut d = *a;
        // The colours of his armour come with the first real piece of it.
        if g.chest >= 1 {
            (d.dyes.cloth, d.dyes.leather, d.broad) = (b.dyes.cloth, b.dyes.leather, b.broad);
        }
        if g.legs >= 1 {
            d.dyes.cloth2 = b.dyes.cloth2;
        }
        let casts = self.class.casts();
        d.boots = match g.boots {
            0 => Boots::Bare,
            1 => if self.class == Class::Berserker { Boots::Fur } else { Boots::High },
            _ => b.boots,
        };
        d.legs = match g.legs {
            0 => Legs::Rags,
            1 => if self.class == Class::Knight { Legs::Leather } else { Legs::Cloth },
            _ => b.legs,
        };
        d.sleeves = match g.sleeves {
            0 => Sleeves::Wraps,
            1 => if casts { Sleeves::Cloth } else { Sleeves::Bracer },
            _ => b.sleeves,
        };
        (d.chest, d.skirt) = match (g.chest, self.class) {
            (0, _) => (Chest::Rags, Skirt::None),
            (1, Class::Berserker) => (Chest::Bare, Skirt::Strips),
            (1, _) if casts => (Chest::Robe, Skirt::Coat),
            (1, _) => (Chest::Leather, Skirt::Strips),
            (2, Class::Knight) => (Chest::Mail, Skirt::Strips),
            _ => (b.chest, b.skirt),
        };
        d.pads = match g.pads {
            0 => Pads::None,
            1 => if self.class == Class::Berserker { Pads::Fur } else { Pads::Leather },
            2 if self.class == Class::Knight => Pads::Plate,
            _ => b.pads,
        };
        (d.head, d.mask, d.beard) = match (g.head, self.class) {
            (0, _) => (a.head, false, a.beard),
            (1, Class::Knight) => (Head::Cap, false, a.beard),
            (1, Class::Berserker) => (Head::Crest, false, Beard::Full),
            (1, _) => (Head::Hood, false, a.beard),
            _ => (b.head, b.mask, if matches!(b.head, Head::Shade | Head::Helm | Head::Visor | Head::Horned) { Beard::None } else { a.beard }),
        };
        d.cape = match g.cape {
            0 => Cape::None,
            1 => Cape::Short,
            _ => b.cape,
        };
        let l = g.weapon.saturating_sub(1).min(3);
        (d.weapon, d.off) = match (g.weapon, self.class) {
            (0, _) => (Arm::None, Arm::None),
            (_, Class::Knight) if self.great && l >= 2 => (Arm::Great(l), Arm::None),
            (_, Class::Knight) => (Arm::Sword(l), if l >= 1 { Arm::Shield(l) } else { Arm::None }),
            (_, Class::Berserker) if self.great && l >= 1 => (Arm::GreatAxe(l), Arm::None),
            (_, Class::Berserker) => (Arm::Axe(l), if l >= 1 { Arm::Axe(l) } else { Arm::None }),
            (_, Class::Assassin) => (Arm::Dagger(l), if l >= 1 { Arm::Dagger(l) } else { Arm::None }),
            (_, Class::Ranger) => (Arm::Bow(l), Arm::None),
            _ => (Arm::Staff(l), Arm::None),
        };
        d
    }
}

/// People he meets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Folk {
    Farmer,
    Wife,
    Elder,
    Boy,
    Merchant,
    Keeper,
    Miner,
    Woodcutter,
    Smith,
    Dwarf,
    OldSmith,
    Hermit,
    Witch,
    Monk,
    Bard,
    Bandit,
    Chief,
    Guard,
    Rival,
    Cultist,
    Skeleton,
    BoneKnight,
    Princess,
    /// Those who may go with him.
    Archer,
    Squire,
    Thief,
    Shieldmaid,
}

#[cfg(feature = "workbench")]
pub const FOLK: [Folk; 27] = [
    Folk::Farmer, Folk::Wife, Folk::Elder, Folk::Boy, Folk::Merchant, Folk::Keeper, Folk::Miner, Folk::Woodcutter, Folk::Smith, Folk::Dwarf, Folk::OldSmith, Folk::Hermit, Folk::Witch, Folk::Monk, Folk::Bard, Folk::Bandit,
    Folk::Chief, Folk::Guard, Folk::Rival, Folk::Cultist, Folk::Skeleton, Folk::BoneKnight, Folk::Princess, Folk::Archer, Folk::Squire, Folk::Thief, Folk::Shieldmaid,
];

/// What one of them wears, and how tall he or she is compared with a man of 2 m.
pub fn folk(f: Folk, rng: &mut Rng) -> (Dress, f32) {
    let cloths = [0x7A5A3E, 0x5E6B4A, 0x4A5E72, 0x8A4A3A, 0x9A7A46, 0x6A4E66, 0x4E5A50];
    let c = |rng: &mut Rng| -> Rgb { shade(hex(pick(rng, &cloths)), rng.signed() * 0.08) };
    let dyes = Dyes {
        skin: hex(pick(rng, &[0xE2B08A, 0xD29A70, 0xB87C54, 0x8E5A3C, 0xEBC3A2])),
        hair: hex(pick(rng, &[0x2A1E1C, 0x4A2E20, 0x7A3A1E, 0xB98A4E, 0x1C1A20])),
        cloth: c(rng),
        cloth2: shade(c(rng), -0.35),
        leather: hex(pick(rng, &[0x5A3A28, 0x4A3222, 0x6A4A30])),
        metal: hex(0x7E838E),
        trim: hex(pick(rng, &[0xC9A46A, 0xB98A5A, 0xD8C8A0])),
        gem: hex(0xFFB03A),
        scarf: hex(pick(rng, &[0x8A3A2E, 0x3E6A5A, 0xC2913E, 0x47608A])),
    };
    let base = Dress { dyes, chest: Chest::Shirt, sleeves: Sleeves::Cloth, legs: Legs::Cloth, boots: Boots::Shoes, seed: rng.unit(), ..Dress::default() };
    let dark = Dyes { cloth: hex(0x3A3038), cloth2: hex(0x24202A), leather: hex(0x3A2822), metal: hex(0x5C606A), trim: hex(0x9A8A6A), gem: hex(0xFF4A2A), ..dyes };
    let old = Dyes { hair: hex(0xD8D4CC), ..dyes };
    let any = pick(rng, &[Head::Hair, Head::Long, Head::Bald, Head::Straw]);
    let beard = pick(rng, &[Beard::None, Beard::Stubble, Beard::Full]);
    match f {
        Folk::Farmer => (Dress { head: Head::Straw, beard, weapon: pick(rng, &[Arm::Fork, Arm::Scythe, Arm::None]), belly: 0.02, ..base }, 0.98),
        Folk::Wife => (Dress { head: Head::Scarf, skirt: Skirt::Robe, chest: Chest::Robe, broad: 0.90, ..base }, 0.92),
        Folk::Elder => (Dress { dyes: old, head: pick(rng, &[Head::Bald, Head::Long, Head::Hood]), beard: Beard::Long, skirt: Skirt::Robe, chest: Chest::Robe, sleeves: Sleeves::Wide, weapon: Arm::Staff(0), broad: 0.94, ..base }, 0.94),
        Folk::Boy => (Dress { head: Head::Hair, chest: Chest::Rags, legs: Legs::Rags, boots: Boots::Bare, sleeves: Sleeves::Bare, weapon: pick(rng, &[Arm::Stick, Arm::None]), broad: 1.05, ..base }, 0.62),
        Folk::Merchant => (Dress { head: pick(rng, &[Head::Hat, Head::Scarf, Head::Cap]), beard: Beard::Full, chest: Chest::Robe, skirt: Skirt::Coat, belly: 0.09, broad: 1.08, off: Arm::Purse, pads: Pads::Fur, boots: Boots::High, ..base }, 0.96),
        Folk::Keeper => (Dress { head: any, beard, chest: Chest::Apron, belly: 0.08, broad: 1.08, off: Arm::Mug, ..base }, 0.98),
        Folk::Miner => (Dress { head: Head::Cap, beard: Beard::Full, chest: Chest::Leather, weapon: Arm::Pick, off: Arm::Lantern, sleeves: Sleeves::Bracer, boots: Boots::High, broad: 1.06, ..base }, 0.97),
        Folk::Woodcutter => (Dress { head: any, beard: Beard::Full, chest: Chest::Fur, weapon: Arm::WoodAxe, sleeves: Sleeves::Bracer, boots: Boots::High, broad: 1.12, ..base }, 1.06),
        Folk::Smith => (Dress { head: Head::Bald, beard: Beard::Full, chest: Chest::Apron, sleeves: Sleeves::Bare, weapon: Arm::SmithHammer, broad: 1.24, belly: 0.06, boots: Boots::High, ..base }, 1.12),
        Folk::Dwarf => (Dress { head: pick(rng, &[Head::Horned, Head::Helm, Head::Bald]), beard: Beard::Long, chest: pick(rng, &[Chest::Apron, Chest::Mail]), sleeves: Sleeves::Bracer, weapon: Arm::SmithHammer, broad: 1.50, belly: 0.06, boots: Boots::High, pads: Pads::Plate, ..base }, 0.68),
        Folk::OldSmith => (Dress { dyes: old, head: Head::Braid, chest: Chest::Apron, sleeves: Sleeves::Gauntlet, weapon: Arm::SmithHammer, broad: 1.02, boots: Boots::High, skirt: Skirt::Coat, ..base }, 0.94),
        Folk::Hermit => (Dress { dyes: old, head: Head::Long, beard: Beard::Long, chest: Chest::Rags, legs: Legs::Rags, boots: Boots::Wraps, sleeves: Sleeves::Wraps, weapon: Arm::Staff(1), cape: Cape::Torn, broad: 0.92, ..base }, 0.96),
        Folk::Witch => (Dress { dyes: Dyes { cloth: hex(0x2E2A3A), cloth2: hex(0x4A2A4E), trim: hex(0x7ABF5A), gem: hex(0x9AFF5A), hair: hex(0x9AA09A), ..dyes }, head: Head::Hat, chest: Chest::Robe, skirt: Skirt::Robe, sleeves: Sleeves::Wide, weapon: Arm::Staff(1), cape: Cape::Torn, broad: 0.86, ..base }, 0.92),
        Folk::Monk => (Dress { dyes: Dyes { cloth: hex(0xC2622A), cloth2: hex(0x8A2A22), trim: hex(0xE8B04A), ..dyes }, head: Head::Bald, chest: Chest::Robe, skirt: Skirt::Robe, sleeves: Sleeves::Wide, broad: 0.96, ..base }, 0.97),
        Folk::Bard => (Dress { head: pick(rng, &[Head::Hat, Head::Long]), chest: Chest::Shirt, skirt: Skirt::Coat, cape: Cape::Short, weapon: Arm::Guitar, boots: Boots::High, broad: 0.95, ..base }, 0.98),
        Folk::Bandit => (
            Dress {
                dyes: Dyes { scarf: hex(0x3A3432), ..dark },
                head: pick(rng, &[Head::Hood, Head::Shade, Head::Crest, Head::Cap, Head::Bald]),
                mask: rng.chance(0.7),
                chest: pick(rng, &[Chest::Leather, Chest::Fur, Chest::Rags, Chest::Bare]),
                pads: pick(rng, &[Pads::None, Pads::Leather, Pads::Fur, Pads::Plate]),
                sleeves: pick(rng, &[Sleeves::Wraps, Sleeves::Bracer]),
                legs: Legs::Leather,
                boots: Boots::High,
                skirt: pick(rng, &[Skirt::None, Skirt::Strips]),
                cape: pick(rng, &[Cape::None, Cape::Torn, Cape::Short]),
                weapon: pick(rng, &[Arm::Axe(0), Arm::Axe(1), Arm::Sword(1), Arm::Club, Arm::Sword(0), Arm::Dagger(1)]),
                off: pick(rng, &[Arm::None, Arm::None, Arm::Shield(0)]),
                broad: rng.range(0.94, 1.16),
                ..base
            },
            rng.range(0.95, 1.06),
        ),
        Folk::Chief => (Dress { dyes: Dyes { trim: hex(0xE0C89A), ..dark }, motif: Motif::Horn, head: pick(rng, &[Head::Horned, Head::Skull]), beard: Beard::Full, chest: Chest::Fur, pads: Pads::Great, sleeves: Sleeves::Gauntlet, legs: Legs::Leather, boots: Boots::Fur, skirt: Skirt::Strips, cape: Cape::Fur, weapon: pick(rng, &[Arm::GreatAxe(2), Arm::Hammer(1)]), broad: 1.28, ..base }, 1.18),
        Folk::Guard => (Dress { dyes: Dyes { metal: hex(0x9AA0AC), ..dyes }, head: Head::Kettle, chest: Chest::Mail, pads: Pads::Leather, sleeves: Sleeves::Bracer, legs: Legs::Leather, boots: Boots::High, skirt: Skirt::Strips, weapon: Arm::Spear(0), off: Arm::Shield(1), ..base }, 1.0),
        Folk::Rival => (Dress { dyes: Dyes { cloth: hex(0x1E1A22), cloth2: hex(0x16141A), metal: hex(0x2E3038), trim: hex(0xC93A2E), gem: hex(0xFF2A2A), ..dark }, motif: pick(rng, &[Motif::Spike, Motif::Thorn, Motif::Horn]), head: pick(rng, &[Head::Visor, Head::Horned]), chest: Chest::Plate, pads: Pads::Great, sleeves: Sleeves::Gauntlet, legs: Legs::Plate, boots: Boots::Greaves, skirt: Skirt::Tassets, cape: Cape::Torn, weapon: Arm::Great(3), broad: 1.10, ..base }, 1.10),
        Folk::Cultist => (Dress { dyes: Dyes { cloth: hex(0x5A1420), cloth2: hex(0x241018), trim: hex(0xE0B04A), gem: hex(0xFFC83A), ..dark }, head: Head::Shade, chest: Chest::Robe, skirt: Skirt::Robe, sleeves: Sleeves::Wide, weapon: pick(rng, &[Arm::Staff(2), Arm::Dagger(2), Arm::Scythe]), broad: 0.94, ..base }, 1.0),
        Folk::Skeleton => (Dress { dyes: Dyes { gem: hex(0x7AF0FF), metal: hex(0x6A5A4E), ..dark }, head: Head::Bone, chest: Chest::Bone, sleeves: Sleeves::Bone, legs: Legs::Bone, boots: Boots::Bone, skirt: pick(rng, &[Skirt::None, Skirt::Strips]), weapon: pick(rng, &[Arm::Sword(0), Arm::Axe(0), Arm::Spear(0), Arm::Scythe]), off: pick(rng, &[Arm::None, Arm::Shield(0)]), ..base }, rng.range(0.95, 1.04)),
        Folk::BoneKnight => (Dress { dyes: Dyes { gem: hex(0x7AF0FF), metal: hex(0x4E4A52), trim: hex(0xC9B07A), cloth: hex(0x3A2A3E), ..dark }, motif: Motif::Skull, head: Head::Bone, chest: Chest::Plate, pads: Pads::Great, sleeves: Sleeves::Gauntlet, legs: Legs::Bone, boots: Boots::Greaves, skirt: Skirt::Tassets, cape: Cape::Torn, weapon: Arm::Great(1), ..base }, 1.12),
        Folk::Princess => (Dress { dyes: Dyes { cloth: hex(pick(rng, &[0xE8E0D2, 0x9A2A4A, 0x3A6A9A])), cloth2: hex(0xC9A24A), trim: hex(0xF0C860), gem: hex(0xFF5A8A), ..dyes }, head: Head::Crown, chest: Chest::Gown, skirt: Skirt::Robe, sleeves: Sleeves::Wide, cape: Cape::Long, weapon: pick(rng, &[Arm::None, Arm::Sword(2)]), broad: 0.84, ..base }, 0.93),
        Folk::Archer => (Dress { dyes: Dyes { cloth: hex(0x3E5A3A), cloth2: hex(0x2E2A26), trim: hex(0xD9B06A), ..dyes }, head: Head::Braid, chest: Chest::Leather, pads: Pads::Leather, sleeves: Sleeves::Bracer, legs: Legs::Leather, boots: Boots::High, skirt: Skirt::Strips, cape: Cape::Short, weapon: Arm::Bow(2), broad: 0.88, ..base }, 0.95),
        Folk::Squire => (Dress { head: Head::Cap, chest: Chest::Mail, sleeves: Sleeves::Bracer, legs: Legs::Leather, boots: Boots::High, skirt: Skirt::Strips, weapon: Arm::Sword(1), off: Arm::Shield(1), broad: 0.92, ..base }, 0.90),
        Folk::Thief => (Dress { dyes: Dyes { cloth: hex(0x2A2E3E), cloth2: hex(0x1E2028), trim: hex(0x8AA0B8), gem: hex(0xB6FF5A), ..dark }, head: Head::Hood, mask: true, chest: Chest::Leather, pads: Pads::Leather, sleeves: Sleeves::Bracer, legs: Legs::Leather, boots: Boots::High, skirt: Skirt::Strips, cape: Cape::Torn, weapon: Arm::Dagger(2), off: Arm::Dagger(2), broad: 0.90, ..base }, 0.96),
        Folk::Shieldmaid => (Dress { dyes: Dyes { cloth: hex(0x7A2A22), cloth2: hex(0x33282A), metal: hex(0xA4ACB8), trim: hex(0xE0BC6A), hair: hex(0xC9843E), ..dyes }, motif: Motif::Wing, head: Head::Braid, chest: Chest::Mail, pads: Pads::Fur, sleeves: Sleeves::Bracer, legs: Legs::Leather, boots: Boots::Fur, skirt: Skirt::Strips, cape: Cape::Short, weapon: Arm::Axe(2), off: Arm::Shield(1), broad: 0.96, ..base }, 0.98),
    }
}

/// For the workbench: `Knight0` to `Knight3`, or one of the folk.
#[cfg(feature = "workbench")]
pub fn by_name(n: &str, seed: f32) -> (Dress, f32) {
    let seed = std::env::var("SAGA_SEED").ok().and_then(|z| z.parse().ok()).unwrap_or(0.0) + seed;
    let mut rng = Rng::new(seed, 0xF01C);
    for c in CLASSES {
        if let Some(l) = n.strip_prefix(&format!("{c:?}")) {
            let l: u8 = l.parse().unwrap_or(3);
            let hero = Hero::new(c, &mut rng);
            let gear = Gear { weapon: if l == 0 { 0 } else { l + 1 }, ..Gear::all(l) };
            return (hero.dress(&gear), hero.size);
        }
    }
    let who = FOLK.into_iter().find(|f| format!("{f:?}") == n).unwrap_or(Folk::Farmer);
    folk(who, &mut rng)
}
