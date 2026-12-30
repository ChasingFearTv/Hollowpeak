//! Which ground, snow and woods a place shows, for the worlds of every generator: Gen.cover, Gen.white, Gen.leaf.
use crate::blocks::*;
use crate::ecology::{self, Kind};
use crate::land::{SEA, clamp};
use crate::world::{Col, World};

pub const MARSH: i32 = 14;
pub const MOOR: i32 = 15;
pub const ELDER: i32 = 16;
pub const BADLANDS: i32 = 17;
pub const GLADE: i32 = 18;

/// Leaf colour seen from far away.
pub fn leaf(o: &Col) -> u16 {
    if o.habitat >= 0 {
        return ecology::leaf(ecology::species(o, 0.4, false));
    }
    if o.mm > 0.3 {
        return L_PINE;
    }
    match o.surface_bio {
        2 => L_AUTUMN,
        3 => L_CHERRY,
        7 | 8 | MOOR => L_PINE,
        5 => L_ACACIA,
        6 => L_JUNGLE,
        MARSH => L_WILLOW,
        ELDER => L_ELDER,
        _ => L_OAK,
    }
}

impl World {
    /// How deep in the snow a place lies, for land seen from afar: 0 far below the snow line, one half at it, 1 far above.
    pub fn white(&self, o: &Col, y: f64, x: f64, z: f64) -> f64 {
        let nn = self.n.n2(x * 0.09, z * 0.09);
        if self.style.ecology {
            return ecology::snow(o, y, nn, self.style.wilds);
        }
        if o.scar > 0.5 || y < SEA + 2. || o.surface_bio == 4 || o.surface_bio == BADLANDS && y < SEA + 172. + o.t * 62. {
            return 0.;
        }
        if o.surface_bio == 7 || o.surface_bio == 29 {
            return 1.;
        }
        clamp(0.5 + (y - (SEA + 172. + o.t * 62. + nn * 12.)) / 80., 0., 1.)
    }

    pub fn snow_tree(&self, o: &Col, x: f64, z: f64) -> bool {
        if self.style.ecology {
            return self.white(o, o.h, x, z) > 0.52;
        }
        o.bio == 7 || o.bio == 29 || self.cover(o, 1., o.h, x, z) == SNOW
    }

    /// What the ground is made of on top. ny: how upright the surface is.
    pub fn cover(&self, o: &Col, ny: f64, y: f64, x: f64, z: f64) -> u16 {
        let n = &self.n;
        let nn = n.n2(x * 0.09, z * 0.09);
        if self.style.ecology {
            return ecology::surface(o, ny, y, nn, self.style.wilds);
        }
        let snow = SEA + 172. + o.t * 62. + nn * 12.;
        let bio = o.surface_bio;
        if o.scar > 0.5 {
            return if nn > 0.1 { SLATE } else { STONE };
        }
        if ny < 0.56 + nn * 0.06 {
            return if y > snow && ny > 0.4 {
                SNOW
            } else if o.wd + nn * 0.10 + n.n2(x * 0.021 + 40., z * 0.021) * 0.16 > 0.3 {
                REDROCK
            } else {
                STONE
            };
        }
        if o.edge < 0.8 && y > SEA - 0.5 {
            return if o.foam > 0.5 || o.mm > 0.15 {
                STONE
            } else if nn > 0.3 {
                CLAY
            } else if nn < -0.3 && o.wd < 0.2 {
                STONE
            } else {
                SAND
            };
        }
        if y < SEA - 1. {
            return match bio == MARSH {
                true if nn > 0.1 => CLAY,
                true => DIRT,
                false if nn > 0.35 => CLAY,
                false => SAND,
            };
        }
        if y < SEA + 1.6 && (o.land < 0.98 || o.wd > 0.2) || bio == 4 {
            return SAND;
        }
        if bio == BADLANDS {
            let q = n.n2(x * 0.019 + 7., z * 0.019);
            return if q > 0.16 {
                REDROCK
            } else if q > -0.10 {
                SAND
            } else {
                GRASS
            };
        }
        if y > snow {
            return SNOW;
        }
        if (bio == ELDER || bio == GLADE) && o.mm < 0.45 && n.n2(x * 0.05, z * 0.05 + 9.) > 0.30 {
            return MOSS;
        }
        match bio {
            25 if nn > -0.12 => return REDROCK,
            30 if nn > 0.03 => return SAND,
            29 => return SNOW,
            MOOR if nn > 0.34 => return STONE,
            _ => {}
        }
        if bio == 7 || bio == 8 && n.n2(x * 0.03, z * 0.03) + nn * 0.3 > 0.28 { SNOW } else { GRASS }
    }
}

/// A tree, rock or bush: Gen.Tree.
#[derive(Clone, Copy)]
pub struct Tree {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub seed: i32,
    pub snowy: bool,
    pub height: i32,
    pub crown: f64,
}
