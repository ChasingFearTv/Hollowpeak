//! Dresses buildings in the material library: Dressing.java. Only the material of blocks, slabs and stairs is exchanged, and
//! only where nearly every piece of it can follow. Worlds of the WILDS generator only.
use super::blueprint::Blueprint;
use super::facts::Facts;
use super::ids::*;
use super::plan::{NONE, Plan, Vol};
use crate::noise::Noise;
use crate::world::World;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Name of the set of rules for a building.
pub type Look = &'static str;

/// Old block = what may stand in its place, one of them for the whole building ("-" keeps the old one), then after ":" what is worked in here and there.
const RULES: [(Look, &str); 19] = [
    ("town", "COBBLE=-,fieldstone,fieldstone BR_STONE=-,hewn_limestone,gothic_ashlar BR_SLATE=-,gothic_ashlar,polished_granite PLASTER=-,lime_plaster MARBLE=-,pearl_marble,polished_limestone P_OAK=-,weathered_oak P_BIRCH=-,carved_silverwood P_CHERRY=-,ornate_walnut P_PALM=-,driftwood LOG_OAK=-,smoked_oak_beams BR_SAND=-,carved_sandstone,banded_sandstone,adobe_brick BR_CLAY=-,adobe_brick THATCH=-,reed_thatch ROOF_RED=terracotta_pantiles ROOF_BLUE=blue_slate ROOF_TEAL=blue_glazed_roof"),
    ("gothic", "COBBLE=fieldstone,gothic_ashlar BR_STONE=gothic_ashlar:trefoil_frieze BR_SLATE=gothic_ashlar:gargoyle_relief PLASTER=lime_plaster,cathedral_tracery MARBLE=midnight_marble,cathedral_tracery P_OAK=darkwood_panels LOG_OAK=smoked_oak_beams BR_SAND=hewn_limestone BR_CLAY=lane_cobblestone ROOF_RED=scalloped_black_slate ROOF_BLUE=scalloped_black_slate ROOF_TEAL=scalloped_black_slate"),
    ("bright", "COBBLE=polished_limestone,fieldstone BR_STONE=polished_limestone,pearl_marble:enchanted_masonry BR_SLATE=polished_granite PLASTER=-,lime_plaster MARBLE=pearl_marble:gold_inlaid_stone P_OAK=carved_silverwood P_BIRCH=carved_silverwood P_CHERRY=ornate_walnut BR_SAND=polished_limestone,ivory_fan_mosaic BR_CLAY=jade_ceramic,rose_marble ROOF_RED=blue_glazed_roof ROOF_BLUE=blue_glazed_roof ROOF_TEAL=blue_glazed_roof"),
    ("ruin", "COBBLE=-,fieldstone BR_STONE=crumbling_masonry:mossbound_ruins BR_MOSSY=mossbound_ruins BR_SLATE=-,cracked_flagstone P_OAK=weathered_oak LOG_OAK=-,decaying_heartwood BR_SAND=sunworn_inscriptions,carved_sandstone MARBLE=-,cathedral_tracery"),
    ("CASTLE", "COBBLE=-,fieldstone BR_STONE=-,gothic_ashlar,hewn_limestone:gargoyle_relief BR_SLATE=-,gothic_ashlar P_OAK=darkwood_panels,weathered_oak MARBLE=-,midnight_marble"),
    ("INN", "COBBLE=fieldstone P_OAK=-,weathered_oak PLASTER=lime_plaster LOG_OAK=smoked_oak_beams"),
    ("FARM", "COBBLE=fieldstone P_OAK=weathered_oak PLASTER=lime_plaster"),
    ("LIGHT", "COBBLE=coastal_limestone BR_STONE=coastal_limestone,polished_limestone P_OAK=driftwood P_PALM=driftwood"),
    ("WATCH", "COBBLE=-,fieldstone BR_STONE=-,hewn_limestone,crumbling_masonry P_OAK=weathered_oak"),
    ("VILLA", "MARBLE=pearl_marble,rose_marble,emerald_marble P_CHERRY=-,ornate_walnut P_BIRCH=-,carved_silverwood"),
    ("SHRINE", "MARBLE=-,pearl_marble BR_STONE=-,trefoil_frieze"),
    ("TOMB", "BR_STONE=gothic_ashlar:crypt_relief BR_SLATE=gothic_ashlar:crypt_relief MARBLE=midnight_marble"),
    ("CHAPEL", "BR_STONE=gothic_ashlar:cathedral_tracery BR_SLATE=gothic_ashlar MARBLE=cathedral_tracery P_OAK=darkwood_panels"),
    ("CRYPT", "BR_MOSSY=damp_dungeon_wall COBBLE=cracked_flagstone MARBLE=crypt_relief"),
    ("FORT", "BR_STONE=crumbling_masonry BR_MOSSY=mossbound_ruins COBBLE=cracked_flagstone"),
    ("TEMPLE", "BR_SAND=carved_sandstone:sunworn_inscriptions MARBLE=broken_mosaic,oasis_mosaic"),
    ("FORGE", "BR_SLATE=black_tuff:emberstone COBBLE=blacksmith_hearth,columnar_basalt M_COPPER=oxidized_copper"),
    ("TOWER", "MARBLE=pearl_marble P_BIRCH=carved_silverwood BR_SLATE=gothic_ashlar:runic_tiles"),
    ("BUNKER", "BR_SLATE=reinforced_concrete:service_panel BR_STONE=diamond_tread M_IRON=riveted_steel:signal_lights,ventilation_slats,hazard_plating"),
];

struct Swap {
    whole: Vec<i32>,
    here: Vec<i32>,
}
type Swaps = HashMap<i32, Swap>;

static READ: LazyLock<HashMap<Look, Swaps>> = LazyLock::new(|| {
    let items = |s: &str| -> Vec<i32> { s.split(',').map(|n| if n == "-" { 0 } else { LIB0 + LIBRARY.iter().position(|l| *l == n).expect("a material of the library") as i32 }).collect() };
    let swap = |s: &str| {
        let (old, new) = s.split_once('=').unwrap();
        let (whole, here) = new.split_once(':').map_or((new, None), |(a, b)| (a, Some(b)));
        (block(old), Swap { whole: items(whole), here: here.map_or(Vec::new(), items) })
    };
    RULES.iter().map(|(k, r)| (*k, r.split(' ').map(swap).collect())).collect()
});

fn block(name: &str) -> i32 {
    match name {
        "BR_CLAY" => BR_CLAY,
        "BR_MOSSY" => BR_MOSSY,
        "BR_SAND" => BR_SAND,
        "BR_SLATE" => BR_SLATE,
        "BR_STONE" => BR_STONE,
        "COBBLE" => COBBLE,
        "LOG_OAK" => LOG_OAK,
        "MARBLE" => MARBLE,
        "M_COPPER" => M_COPPER,
        "M_IRON" => M_IRON,
        "PLASTER" => PLASTER,
        "P_BIRCH" => P_BIRCH,
        "P_CHERRY" => P_CHERRY,
        "P_OAK" => P_OAK,
        "P_PALM" => P_PALM,
        "ROOF_BLUE" => ROOF_BLUE,
        "ROOF_RED" => ROOF_RED,
        "ROOF_TEAL" => ROOF_TEAL,
        "THATCH" => THATCH,
        _ => unreachable!("{name}"),
    }
}

/// The rules of this name, or those for ruins.
pub fn or_ruin(name: Look) -> Look {
    if READ.contains_key(name) { name } else { "ruin" }
}

/// Can this voxel keep its form in another material?
fn fits(f: &Facts, v: i32) -> bool {
    let s = f.shape(v);
    s == S_CUBE || s == S_SLAB || (S_STAIR..S_STAIR + 4).contains(&s)
}
fn pick(l: &[i32], h: f64) -> i32 {
    l[(l.len() - 1).min((h * l.len() as f64) as usize)]
}

/// Counts how often each block is there, and how often in a form that cannot follow.
struct Count([i32; 256], [i32; 256]);
impl Count {
    fn of(f: &Facts, cells: impl Iterator<Item = i32>) -> Count {
        let mut c = Count([0; 256], [0; 256]);
        for v in cells {
            let id = (v & 255) as usize;
            c.0[id] += 1;
            c.1[id] += i32::from(!fits(f, v));
        }
        c
    }
    /// The materials chosen for a building at x, z that belongs to a place at tx, tz. Houses of one town mostly agree.
    fn choose(&self, n: &Noise, rules: &Swaps, [x, z, tx, tz]: [i32; 4]) -> HashMap<i32, i32> {
        let mut to = HashMap::new();
        for (&id, s) in rules {
            let (all, odd) = (self.0[id as usize], self.1[id as usize]);
            if all == 0 || odd * 7 > all {
                continue;
            }
            let own = n.hash(x, z, 811 + id) < 0.35;
            let m = pick(&s.whole, if own { n.hash(x, z, 821 + id) } else { n.hash(tx, tz, 831 + id) });
            if m > 0 {
                to.insert(id, m);
            }
        }
        to
    }
}
fn swapped(f: &Facts, here: &[i32], m: i32, v: i32, h: f64) -> i32 {
    let s = f.shape(v);
    f.form(if !here.is_empty() && h < 0.045 && s == S_CUBE { pick(here, h / 0.045) } else { m }, s)
}

/// Dresses a building that will stand at x, z.
pub fn dress(w: &World, p: &Plan, b: &mut Blueprint, x: i32, z: i32) {
    let Some(rules) = READ.get(p.look) else { return };
    let f = &w.facts;
    let to = Count::of(f, b.cells.iter().map(|c| c[3])).choose(&w.n, rules, [x, z, p.at[0], p.at[2]]);
    for c in &mut b.cells {
        let id = c[3] & 255;
        if let Some(&m) = to.get(&id)
            && fits(f, c[3])
        {
            c[3] = swapped(f, &rules[&id].here, m, c[3], w.n.hash(x + c[0] + c[1] * 31, z + c[2], 841));
        }
    }
}

/// The same for the rooms of a dungeon at x, z with these walls and floors, once they are finished.
pub fn dress_rooms(w: &World, look: Look, v: &mut Vol, x: i32, z: i32, wall: i32, floor: i32) {
    let Some(rules) = READ.get(look) else { return };
    let f = &w.facts;
    let to = Count::of(f, v.v.iter().map(|&q| q as i32).filter(|&q| q != NONE)).choose(&w.n, rules, [x, z, x, z]);
    for i in 0..v.v.len() {
        let q = v.v[i] as i32;
        if q == NONE || v.r[i] != 0 {
            continue;
        }
        let mut id = q & 255;
        if id == floor && v.v.get(i + 1).is_some_and(|&u| f.is(u as i32, K_CUBE)) {
            id = wall; // floor stones that mend a wall look like the wall
        }
        if let Some(&m) = to.get(&id)
            && fits(f, q)
        {
            v.v[i] = swapped(f, &rules[&id].here, m, q, w.n.hash(i as i32, x, 851)) as u16;
        }
    }
}
