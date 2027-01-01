//! The 24 beds of rivers, lakes, lagoons and the sea, and the 24 plants of the waters. core/src/waters.rs says where they lie and grow;
//! here they get names, pictures and what a player needs to know. Their pictures come from art/aquatic, see tools/aquatic.py.
use crate::hp::labpbr::{Body, Source};
use crate::prelude::*;
use std::path::PathBuf;

/// The first bed and the last, as in core/src/waters.rs.
pub const FIRST: i32 = 198;
pub const LAST: i32 = 221;
pub const COUNT: i32 = LAST - FIRST + 1;
/// Ground number of the first bed in the shaders; the painted ones end before it.
pub const GROUND: i32 = 16;
pub const SPRAY_FERN: i32 = 70;
pub const CASCADE_MOSS: i32 = 72;

/// Picture, name, block whose tool, hardness, steps and drop it shares, mean colour for the time before the pictures are read.
const BEDS: [(&str, &str, i32, i32); 24] = [
    ("dune_sand", "Dune Sand", Blocks::SAND, 0xac947c),
    ("shell_grit", "Shell Grit", Blocks::SAND, 0xa18b78),
    ("basalt_shingle", "Basalt Shingle", Blocks::SLATE, 0x383d42),
    ("green_reef", "Green Reef Rock", Blocks::STONE, 0x4f4b37),
    ("iron_lava", "Iron Lava Rock", Blocks::SLATE, 0x594238),
    ("abyss_silt", "Abyss Silt", Blocks::CLAY, 0x414a51),
    ("pearl_sand", "Pearl Sand", Blocks::SAND, 0xd1c4b1),
    ("coral_rubble", "Coral Rubble", Blocks::STONE, 0xb99d7f),
    ("lime_shelf", "Lime Shelf", Blocks::STONE, 0xaf9975),
    ("turquoise_gravel", "Turquoise Gravel", Blocks::SAND, 0x8e907b),
    ("peat", "Peat", Blocks::DIRT, 0x4b3326),
    ("leaf_litter", "Sunken Leaves", Blocks::DIRT, 0x6f4f33),
    ("blue_clay", "Blue Clay", Blocks::CLAY, 0x747e86),
    ("glacial_cobbles", "Glacial Cobbles", Blocks::STONE, 0x5f696f),
    ("pond_moss", "Pond Moss", Blocks::DIRT, 0x505a1d),
    ("reed_sand", "Reed Sand", Blocks::SAND, 0xa99278),
    ("washed_pebbles", "Washed Pebbles", Blocks::STONE, 0x77695b),
    ("slate", "River Slate", Blocks::SLATE, 0x55595d),
    ("ochre_gravel", "Ochre Gravel", Blocks::SAND, 0x815c44),
    ("ripple_sand", "Ripple Sand", Blocks::SAND, 0xad8559),
    ("red_clay", "Red Clay", Blocks::CLAY, 0x8e4a30),
    ("wet_granite", "Wet Granite", Blocks::SLATE, 0x434a51),
    ("moss_cobbles", "Mossy Cobbles", Blocks::STONE, 0x4b492f),
    ("plunge_grit", "Plunge Grit", Blocks::SAND, 0x3a3c3d),
];
/// In the order of SIZE in core/src/waters.rs.
pub const PLANTS: [&str; 24] = [
    "ribbon_kelp", "red_dulse", "sea_fan", "eelgrass", "golden_wrack", "violet_coral", "turtle_grass", "sea_lettuce", "staghorn", "pink_fan", "hornwort", "pondweed",
    "water_milfoil", "tape_grass", "quillwort", "purple_pondweed", "stream_moss", "water_starwort", "slender_reed", "water_crowfoot", "current_grass", "spray_fern", "rock_tuft",
    "cascade_moss",
];
/// In the order in which water.frag and fx.frag know them.
pub const EFFECTS: [&str; 12] = [
    "fall_sheet", "fall_threads", "fall_curtain", "crest_froth", "plunge_foam", "shore_lace", "spray_mist", "splash_droplets", "ripple_ring", "caustic_net", "calm_surface", "wind_surface",
];

pub fn is(id: i32) -> bool {
    (FIRST..=LAST).contains(&id)
}

/// The block whose properties a block shares: itself for all but the beds.
pub fn family(id: i32) -> i32 {
    if is(id) { BEDS[(id - FIRST) as usize].2 } else { id }
}

/// Called while Blocks is being set up. Without their pictures the beds look like their relatives.
pub fn blocks() {
    for (i, &(_, _, kin, avg)) in (FIRST..).zip(&BEDS) {
        Blocks::range(i, i, Blocks::K_SMOOTH as i32, true, true);
        let x = match kin {
            Blocks::SAND => Blocks::X_SAND,
            Blocks::CLAY => Blocks::X_CLAY,
            Blocks::DIRT => Blocks::X_DIRT,
            Blocks::SLATE => Blocks::X_SLATE,
            _ => Blocks::X_STONE,
        };
        Blocks::face(i, x, avg);
    }
}

pub fn items() {
    for (i, b) in (FIRST..).zip(&BEDS) {
        Items::d(i, &s!(b.1));
    }
    for (i, n) in (SPRAY_FERN..).zip(["Spray Fern", "Rock Tuft", "Cascade Moss"]) {
        Items::d(i, &s!(n));
    }
}

/// Where somebody finds it.
pub fn found(id: i32) -> Option<&'static str> {
    Some(match id - FIRST {
        0..=5 => "The bed of the sea: sand and shell grit on the shelf, reef and basalt where it is rocky, silt in the deep",
        6..=9 => "Warm, sheltered lagoons",
        10..=15 => "Beds of lakes and ponds; cobbles where it is cold, clay where it is deep",
        16..=20 => "Beds of rivers: pebbles where they run fast, sand and clay where they are slow",
        21..=23 => "At the lip and in the pool of waterfalls",
        _ if (SPRAY_FERN..=CASCADE_MOSS).contains(&id) => "Damp ledges beside waterfalls",
        _ => return None,
    })
}

fn three(name: &str) -> [PathBuf; 3] {
    let dir = Pictures::st().dir.peek().resolve(&s!("aquatic")).real().to_path_buf();
    ["", "_n", "_s"].map(|q| dir.join(format!("{name}{q}.png")))
}

pub fn there() -> bool {
    let all = BEDS.iter().map(|b| b.0).chain(PLANTS).chain(EFFECTS).flat_map(three);
    for f in all {
        if !f.is_file() {
            Log::info(&cat!("waters: no picture ", &*f.display().to_string(), ", beds borrow those of other blocks and no plants are drawn"));
            return false;
        }
    }
    true
}

pub fn beds() -> Vec<Source> {
    BEDS.iter().map(|b| Source::Lab(three(b.0), Body::default())).collect()
}
pub fn plants() -> Vec<Source> {
    PLANTS.iter().map(|n| Source::Lab(three(n), Body { holes: true, ..Body::default() })).collect()
}
pub fn effects() -> Vec<Source> {
    EFFECTS.iter().map(|n| Source::Lab(three(n), Body { mask: true, ..Body::default() })).collect()
}

/// Gives the beds their layers, from `layer` on.
pub fn place(layer: i32) {
    for m in 0..COUNT {
        Blocks::st().FACE.set(FIRST + m, arr![layer + m, layer + m, layer + m, 0xffffff]);
    }
}
/// Ground number and colour of each layer, see Textures.looks.
pub fn looks(k: &Arr<i32>, layer: i32) {
    for m in 0..COUNT {
        let c = Blocks::st().MAT[FIRST + m].clone();
        k.set(layer + m, GROUND + m + 1 << 24);
        k.set(256 + layer + m, c[0] << 16 | c[1] << 8 | c[2]);
    }
}
