//! Woods, ground and snow: Ecology.java. climate and banks belong to a place, the rest is asked by whoever builds on it.
use crate::blocks::*;
use crate::land::{SEA, Style, clamp, lerp};
use crate::noise::{Noise, ss};
use crate::world::Col;

const MARSH: i32 = 14;

/// Kinds of trees, rocks and bushes, in the order of Grove.KINDS.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Kind {
    Oak,
    Birch,
    Autumn,
    Cherry,
    Cactus,
    Acacia,
    Joak,
    Jungle,
    Giant,
    Pine,
    Palm,
    Willow,
    Shroom,
    Rock,
    Mossrock,
    Redrock,
    BushOak,
    BushAutumn,
    BushCherry,
    BushAcacia,
    BushJungle,
    BushWillow,
}

impl Kind {
    pub fn of(n: usize) -> Kind {
        use Kind::*;
        [Oak, Birch, Autumn, Cherry, Cactus, Acacia, Joak, Jungle, Giant, Pine, Palm, Willow, Shroom, Rock, Mossrock, Redrock, BushOak, BushAutumn, BushCherry, BushAcacia, BushJungle, BushWillow][n]
    }
}

/// What grows in a climate. The species of a guild have a 60/26/14 split before shelter and moisture are considered.
pub struct Profile {
    guild: [Kind; 3],
    pub stone: u16,
    sunny: u16,
    margin: u16,
    shade: u16,
    cover: f64,
}

const fn profile(guild: [Kind; 3], stone: u16, sunny: u16, margin: u16, shade: u16, cover: f64) -> Profile {
    Profile { guild, stone, sunny, margin, shade, cover }
}

pub static HABITATS: [Profile; 31] = {
    use Kind::*;
    [
        profile([Oak, Birch, Oak], STONE, FL_WHITE, FL_YELLOW, TALLGRASS, 0.18),
        profile([Oak, Birch, Oak], STONE, TALLGRASS, FERN, MUSHROOM, 0.23),
        profile([Autumn, Autumn, Birch], STONE, FL_YELLOW, FL_RED, MUSHROOM, 0.19),
        profile([Cherry, Cherry, Birch], STONE, FL_WHITE, FL_RED, FERN, 0.24),
        profile([Cactus, Cactus, Acacia], REDROCK, DEADBUSH, DEADBUSH, DEADBUSH, 0.025),
        profile([Acacia, Acacia, Acacia], STONE, TALLGRASS, FL_YELLOW, DEADBUSH, 0.25),
        profile([Joak, Jungle, Giant], STONE, TALLGRASS, FERN, FERN, 0.34),
        profile([Pine, Pine, Pine], SLATE, HEATHER, DEADBUSH, HEATHER, 0.026),
        profile([Pine, Pine, Birch], SLATE, TALLGRASS, FERN, MUSHROOM, 0.16),
        profile([Pine, Pine, Pine], SLATE, HEATHER, FL_WHITE, FERN, 0.048),
        profile([Palm, Palm, Palm], STONE, TALLGRASS, FL_WHITE, FERN, 0.11),
        profile([Oak, Oak, Oak], SLATE, FERN, GLOWCAP, BIGGLOW, 0.08),
        profile([Oak, Oak, Oak], STONE, STALAG, STALAC, GLOWCAP, 0.04),
        profile([Birch, Oak, Cherry], STONE, FL_WHITE, FL_BLUE, MOONBLOOM, 0.19),
        profile([Willow, Willow, Birch], STONE, TALLGRASS, REED, FERN, 0.31),
        profile([Pine, Pine, Pine], SLATE, HEATHER, HEATHER, TALLGRASS, 0.32),
        profile([Joak, Giant, Oak], STONE, FERN, FERN, MOONBLOOM, 0.25),
        profile([Cactus, Acacia, Cactus], REDROCK, DEADBUSH, DEADBUSH, DEADBUSH, 0.042),
        profile([Shroom, Shroom, Birch], STONE, MOONBLOOM, GLOWCAP, MUSHROOM, 0.26),
        profile([Birch, Oak, Cherry], STONE, FL_YELLOW, FL_WHITE, FL_BLUE, 0.35),
        profile([Birch, Oak, Oak], STONE, TALLGRASS, FERN, MUSHROOM, 0.18),
        profile([Oak, Pine, Oak], SLATE, HEATHER, HEATHER, GLOWCAP, 0.19),
        profile([Cherry, Birch, Oak], STONE, FL_WHITE, FL_YELLOW, FL_RED, 0.36),
        profile([Oak, Birch, Pine], STONE, TALLGRASS, TALLGRASS, FL_WHITE, 0.23),
        profile([Willow, Joak, Birch], SLATE, FERN, MOONBLOOM, GLOWCAP, 0.23),
        profile([Acacia, Cactus, Acacia], REDROCK, DEADBUSH, DEADBUSH, DEADBUSH, 0.046),
        profile([Birch, Willow, Cherry], STONE, MOONBLOOM, FL_BLUE, GLOWCAP, 0.21),
        profile([Oak, Joak, Giant], STONE, FERN, HEATHER, BERRY, 0.34),
        profile([Birch, Acacia, Birch], STONE, FL_WHITE, FL_WHITE, FL_YELLOW, 0.15),
        profile([Pine, Pine, Pine], SLATE, HEATHER, FL_WHITE, HEATHER, 0.05),
        profile([Acacia, Cactus, Acacia], STONE, FL_YELLOW, DEADBUSH, TALLGRASS, 0.122),
    ]
};

impl Col {
    /// Worlds before Ecology have no habitats.
    pub fn profile(&self) -> &'static Profile {
        &HABITATS[self.habitat as usize]
    }
}

impl Profile {
    pub fn pick(&self, r: f64) -> Kind {
        self.guild[if r < 0.60 {
            0
        } else if r < 0.86 {
            1
        } else {
            2
        }]
    }
}

/// How closely crowns stand in the woods of a biome.
pub fn pack(bio: i32) -> f64 {
    match bio {
        0 | 19 | 21 | 28 => 0.62,
        1 => 0.44,
        2 => 0.45,
        3 | 16 => 0.5,
        6 => 0.38,
        8 => 0.4,
        14 | 22 => 0.54,
        18 | 29 => 0.6,
        20 | 24 | 26 => 0.52,
        23 => 0.56,
        27 => 0.42,
        _ => 0.66,
    }
}

/// Habitat and woods, from the numbers of the land.
pub fn climate(l: &Style, o: &mut Col, field: f64, pigment: f64, blended: f64) {
    let row = if o.surface_bio < 9 { o.surface_bio } else { o.surface_bio - 5 };
    let local = l.climate[row as usize][6] * l.trees;
    o.bank = 0.;
    o.patch = pigment * 9.;
    o.exposure = clamp(0.18 + 0.46 * o.mm + (o.h - SEA - 25.) / 230. + 0.32 * field - 0.19 * o.hu, 0., 1.);
    o.habitat = if o.mm > 0.32 { 9 } else { o.surface_bio };
    o.moisture = clamp(0.37 + 0.61 * o.hu - 0.19 * o.t - 0.32 * o.exposure + 0.22 * o.patch, 0., 1.);
    let grove = ss(-0.43, 0.34, field + 0.21 * o.patch);
    o.tree = clamp((0.62 * local + 0.38 * blended) * (0.055 + 1.58 * grove) * (1. - 0.72 * o.exposure), 0., 0.97);
    if l.wilds {
        let [there, chance, groves, _] = l.woods[o.surface_bio as usize];
        if there != 0. {
            let open = 1.9 * ss(-0.30, 0.48, field + 0.17 * o.patch);
            o.tree = clamp((0.84 * chance * l.trees + 0.16 * blended) * lerp(1., open, groves) * (1. - 0.34 * o.exposure), 0., 1.);
        }
    }
    if o.mm > 0.25 {
        o.tree = lerp(o.tree, 0.28 * grove * (1. - o.exposure), ss(0.25, 0.45, o.mm));
    }
    o.tree *= 1. - ss(SEA + 86. + 35. * o.t, SEA + 158. + 35. * o.t, o.h);
}

/// After the rivers. A nearby deeply incised river does not irrigate the cliff above it.
pub fn banks(o: &mut Col, wilds: bool) {
    let fresh = if o.near > 0. { (1. - ss(0., 12., o.edge)) * (1. - ss(1., 8., o.h - o.near)) } else { 0. };
    let sea = if o.land < 0.98 { 1. - ss(SEA, SEA + 4., o.h) } else { 0. };
    o.bank = fresh.max(sea);
    // the pools of the marsh and of Glassroot lie at sea level far inland
    if wilds && o.land >= 0.98 && (o.surface_bio == 24 || o.surface_bio == MARSH) {
        o.bank = o.bank.max(1. - ss(SEA + 0.6, SEA + 3.4, o.h));
    }
    o.moisture = lerp(o.moisture, 1., o.bank);
    if sea > 0.4 && o.mm < 0.2 {
        o.habitat = 10;
        o.tree = if o.t > 0.24 { 0.145 * sea } else { 0. };
    } else if fresh > 0. && o.t > -0.4 {
        o.tree = lerp(o.tree, 0.18, fresh * 0.7);
    }
    if o.wl >= 0. || o.edge < 1.6 || o.h < SEA + 1.1 || o.scar > 0.5 {
        o.tree = 0.;
    }
}

/// The species of a tree here, for a number from 0 to 1.
pub fn species(o: &Col, r: f64, wilds: bool) -> Kind {
    let b = o.surface_bio;
    if wilds && o.mm <= 0.32 {
        if b == 24 && r > 0.965 {
            return Kind::Giant;
        }
        if b == 2 && r > 0.80 && r < 0.90 {
            return Kind::Oak;
        }
    }
    if o.mm > 0.32 {
        return Kind::Pine;
    }
    if o.t > 0.25 && o.bank > 0.37 && (o.habitat == 10 || b == 4 || b == 30 || b == 6) {
        return Kind::Palm;
    }
    if o.bank > 0.42 && o.t > -0.28 && o.t < 0.46 && r < 0.55 {
        return Kind::Willow;
    }
    if b == 8 && o.t < -0.53 || b == 23 && o.exposure > 0.38 {
        return Kind::Pine;
    }
    if (b == 24 || b == 26) && o.moisture < 0.64 {
        return if r > 0.65 { Kind::Joak } else { Kind::Birch };
    }
    if b == 6 && r > 0.90 {
        return Kind::Jungle;
    }
    if b == 27 && r > 0.89 {
        return Kind::Oak;
    }
    o.profile().pick(r)
}

/// The leaves of a species.
pub fn leaf(k: Kind) -> u16 {
    match k {
        Kind::Pine => L_PINE,
        Kind::Birch => L_BIRCH,
        Kind::Autumn => L_AUTUMN,
        Kind::Cherry => L_CHERRY,
        Kind::Jungle | Kind::Joak | Kind::Palm => L_JUNGLE,
        Kind::Acacia | Kind::Cactus => L_ACACIA,
        Kind::Willow => L_WILLOW,
        Kind::Giant => L_ELDER,
        _ => L_OAK,
    }
}

/// How much snow lies: above .52 the ground is white.
pub fn snow(o: &Col, y: f64, grain: f64, wilds: bool) -> f64 {
    if o.scar > 0.5 || y < SEA + 1. || o.wl >= 0. {
        return 0.;
    }
    // the snow line, then cold benches and scoured gaps between drifts
    let high = ss(SEA + 146. + o.t * 60., SEA + 193. + o.t * 60., y - grain * 10.);
    let mut winter = ss(0.52, 0.79, -o.t + 0.04 * o.moisture);
    match o.surface_bio {
        24 | 21 => winter *= 0.16,
        29 | 7 => winter = winter.max(0.81),
        8 => {
            if wilds {
                return high.max(clamp(0.37 + 0.26 * ss(0.55, 0.95, -o.t) + 0.24 * grain + 0.26 * o.patch - 0.26 * o.exposure, 0., 1.));
            }
            winter = (winter * 0.73).max(0.35);
        }
        _ => {}
    }
    high.max(clamp(winter + 0.26 * grain + 0.21 * o.patch - 0.26 * o.exposure, 0., 1.))
}

/// What the ground is made of on top. ny: how upright the surface is.
pub fn surface(o: &Col, ny: f64, y: f64, grain: f64, wilds: bool) -> u16 {
    let bio = o.surface_bio;
    let fleck = grain + 0.48 * o.patch;
    let rock = o.profile().stone;
    if o.scar > 0.5 {
        return if grain > 0.1 { SLATE } else { STONE };
    }
    if ny < 0.53 + 0.07 * grain {
        if ny > 0.43 && snow(o, y, grain, wilds) > 0.84 {
            return SNOW;
        }
        if o.mm > 0.28 {
            return if fleck > 0.01 { SLATE } else { STONE };
        }
        if rock == REDROCK && fleck < -0.28 {
            return if bio == 25 { SLATE } else { CLAY };
        }
        return rock;
    }
    // bare slate shows on the risers between Frostveil's snowy benches
    if wilds && bio == 29 && ny < 0.85 + 0.05 * grain && y > SEA + 2. {
        return if fleck > 0.42 { STONE } else { SLATE };
    }
    if wilds && bio == 24 && y < SEA - 0.45 {
        return if fleck > 0.12 { CLAY } else { SLATE };
    }
    if o.edge < 1.25 || o.wl >= 0. {
        if o.foam > 0.26 || o.fx * o.fx + o.fz * o.fz > 1.5 || o.mm > 0.26 {
            return rock;
        }
        return if fleck + (o.moisture - 0.6) * 0.6 > 0.31 { CLAY } else { SAND };
    }
    if y < SEA - 0.45 {
        return match bio == MARSH {
            true if fleck > 0. => CLAY,
            true => DIRT,
            false if fleck > 0.43 => CLAY,
            false => SAND,
        };
    }
    if o.land < 0.98 && y < SEA + 1.7 {
        return if ny < 0.76 { STONE } else { SAND };
    }
    if snow(o, y, grain, wilds) > 0.52 {
        return SNOW;
    }
    if o.mm > 0.38 && ny < 0.78 + 0.15 * o.exposure {
        return if fleck < 0. { STONE } else { SLATE };
    }
    if o.bank > 0.49 && o.moisture > 0.7 && fleck > 0.18 {
        return if bio == MARSH { CLAY } else { MOSS };
    }
    match bio {
        4 if o.bank > 0.42 => GRASS,
        4 if fleck < -0.58 => REDROCK,
        4 => SAND,
        6 | 16 | 18 | 20 | 27 if fleck + 0.46 * o.moisture > 0.47 => MOSS,
        7 | 29 if fleck < -0.26 => SLATE,
        14 if fleck > 0.42 => CLAY,
        14 if fleck < -0.26 => MOSS,
        15 | 21 if fleck > 0.48 => SLATE,
        17 if fleck > 0.08 => REDROCK,
        17 if fleck > -0.32 => SAND,
        24 if fleck < -0.48 => SLATE,
        24 if fleck > 0.15 => MOSS,
        25 if fleck < -0.44 => SLATE,
        25 if fleck < -0.16 => GRASS,
        25 => REDROCK,
        26 if fleck > 0.4 => MOSS,
        28 if fleck > 0.52 => STONE,
        28 if fleck > 0.32 => SAND,
        30 if o.bank <= 0.32 && fleck >= 0.04 => SAND,
        _ => GRASS,
    }
}

/// Regolith follows the slope, deeper beds follow a dipping horizon. top: what lies on top, depth: blocks below it.
pub fn layer(o: &Col, slope: f64, top: u16, y: i32, depth: i32, dip: f64) -> u16 {
    let soil = clamp(2.6 + 1.6 * o.moisture + o.patch - 2. * slope - o.exposure, 0., 4.);
    if depth as f64 <= soil {
        match top {
            GRASS | MOSS => return if o.bank > 0.66 && depth >= 2 { CLAY } else { DIRT },
            SNOW => return if depth == 1 && slope < 0.36 { SNOW } else { DIRT },
            SAND | CLAY | crate::waters::BED..=crate::waters::LAST => return top,
            _ => {}
        }
    }
    let seam = ((y as f64 + dip * 7. + o.patch * 2.).floor() as i32).rem_euclid(13);
    if o.surface_bio == 17 {
        return if seam < 2 {
            CLAY
        } else if seam == 6 {
            SAND
        } else {
            REDROCK
        };
    }
    if o.surface_bio == 25 {
        return if seam < 4 { SLATE } else { REDROCK };
    }
    if o.profile().stone == SLATE || o.mm > 0.24 {
        return if seam < 5 { STONE } else { SLATE };
    }
    o.profile().stone
}

/// The first whose limit lies above v, or the last.
pub fn pick_between(v: f64, steps: &[(f64, u16)], last: u16) -> u16 {
    steps.iter().find(|s| v < s.0).map_or(last, |s| s.1)
}

/// The plant on a piece of ground, or air.
pub fn ground(o: &Col, soil: u16, shade: f64, colony: f64, roll: f64, variety: f64, sky: bool) -> u16 {
    let p = if sky { &HABITATS[13] } else { o.profile() };
    if !matches!(soil, GRASS | MOSS | CLAY | SAND | REDROCK) {
        return AIR;
    }
    let damp = !sky && o.bank > 0.53 && o.foam < 0.1 && o.t > -0.27;
    if damp && roll < 0.18 + 0.18 * colony {
        return REED;
    }
    if soil == CLAY && !damp || soil == REDROCK || soil == SAND {
        return if !damp && o.moisture < 0.55 && roll < p.cover * 0.42 { DEADBUSH } else { AIR };
    }
    if roll > p.cover * clamp(1. + colony * 1.5, 0.16, 2.) {
        return AIR;
    }
    if shade > 0.62 && !sky {
        let rare = match p.shade {
            BERRY => variety > 0.055,
            MUSHROOM => variety > 0.24,
            MOONBLOOM => variety > 0.14,
            _ => false,
        };
        return if rare { FERN } else { p.shade };
    }
    if !sky && o.moisture > 0.45 && shade > 0.14 && shade < 0.52 && variety < 0.032 {
        return BERRY;
    }
    if p.margin == REED && !damp {
        return if shade > 0.3 { FERN } else { TALLGRASS };
    }
    if sky && variety < 0.11 {
        return MOONBLOOM;
    }
    if shade > 0.32 || variety < 0.25 + 0.3 * colony {
        return p.margin;
    }
    if variety > 0.83 && soil == GRASS && p.sunny != DEADBUSH {
        return TALLGRASS;
    }
    p.sunny
}

/// Does the sea freeze here?
pub fn sea_ice(o: &Col, n: &Noise, x: f64, z: f64, ecology: bool) -> bool {
    if !ecology {
        return o.t < -0.62 && o.bio == 7;
    }
    if o.t > -0.49 || o.wl >= 0. {
        return false;
    }
    let shelf = 0.075 * n.n2(x * 0.037 - 61., z * 0.037) + 0.032 * n.n2(x * 0.146, z * 0.146 + 13.);
    o.t + shelf < -0.62 && (o.surface_bio == 7 || o.surface_bio == 29)
}

/// What stands on the floor of a cave and hangs from its roof. i: the solid block.
pub fn cavern(blocks: &mut [u16], i: usize, y: i32, hollow: bool, n: &Noise, x: i32, z: i32) {
    let floor = blocks[i + 1] == AIR && blocks[i + 2] == AIR;
    let roof = blocks[i - 1] == AIR && blocks[i - 2] == AIR;
    if !floor && !roof {
        return;
    }
    let p = &HABITATS[if hollow { 11 } else { 12 }];
    let drip = n.n2(x as f64 * 0.066 + 81., z as f64 * 0.066 - 23.);
    if floor {
        let roll = n.hash(x.wrapping_mul(3).wrapping_add(y), z, 51);
        if hollow && drip > 0.18 && roll < 0.021 && blocks[i + 3..i + 6] == [AIR; 3] {
            blocks[i + 1] = p.shade;
        } else if roll < p.cover * if drip > 0.03 { 1.8 } else { 0.12 } {
            blocks[i + 1] = if hollow { p.margin } else { p.shade };
        } else if roll > 0.94 && drip > 0.16 {
            blocks[i + 1] = p.sunny;
        }
    }
    if roof && drip > 0.19 && n.hash(x, z.wrapping_mul(3).wrapping_add(y), 52) < 0.095 {
        blocks[i - 1] = HABITATS[12].margin;
    }
}
