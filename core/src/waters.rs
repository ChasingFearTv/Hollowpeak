//! What lies and grows under water in worlds of Gen.Generation.TIDES: 24 beds and 24 plants, each where it belongs. Everything here
//! depends only on the place, so chunks agree at their borders and the land seen from afar has the same beds.
use crate::cover::{BADLANDS, MARSH};
use crate::ecology::pick_between;
use crate::land::SEA;
use crate::noise::Noise;
use crate::world::Col;

/// The beds have the numbers 198 to 221, in the order of the pack.
pub const BED: u16 = 198;
pub const LAST: u16 = 221;
const fn bed_(k: u16) -> u16 {
    BED + k
}
pub const DUNE: u16 = bed_(0);
pub const SHELL_GRIT: u16 = bed_(1);
pub const BASALT: u16 = bed_(2);
pub const REEF: u16 = bed_(3);
pub const IRON_LAVA: u16 = bed_(4);
pub const SILT: u16 = bed_(5);
pub const PEARL: u16 = bed_(6);
pub const RUBBLE: u16 = bed_(7);
pub const LIME: u16 = bed_(8);
pub const TURQUOISE: u16 = bed_(9);
pub const PEAT: u16 = bed_(10);
pub const LITTER: u16 = bed_(11);
pub const BLUE_CLAY: u16 = bed_(12);
pub const GLACIAL: u16 = bed_(13);
pub const POND_MOSS: u16 = bed_(14);
pub const REED_SAND: u16 = bed_(15);
pub const PEBBLES: u16 = bed_(16);
pub const SLATE_BED: u16 = bed_(17);
pub const OCHRE: u16 = bed_(18);
pub const RIPPLE: u16 = bed_(19);
pub const RED_CLAY: u16 = bed_(20);
pub const GRANITE: u16 = bed_(21);
pub const MOSS_COBBLES: u16 = bed_(22);
pub const PLUNGE_GRIT: u16 = bed_(23);

/// Water plants: number + 1 stands in the upper half of the water cell they root in.
pub const KELP: u16 = 1;
pub const DULSE: u16 = 2;
pub const SEA_FAN: u16 = 3;
pub const EELGRASS: u16 = 4;
pub const WRACK: u16 = 5;
pub const VIOLET: u16 = 6;
pub const TURTLE: u16 = 7;
pub const LETTUCE: u16 = 8;
pub const STAGHORN: u16 = 9;
pub const PINK_FAN: u16 = 10;
pub const HORNWORT: u16 = 11;
pub const PONDWEED: u16 = 12;
pub const MILFOIL: u16 = 13;
pub const TAPE: u16 = 14;
pub const QUILLWORT: u16 = 15;
pub const PURPLE: u16 = 16;
pub const STREAM_MOSS: u16 = 17;
pub const STARWORT: u16 = 18;
pub const SLENDER: u16 = 19;
pub const CROWFOOT: u16 = 20;
pub const CURRENT: u16 = 21;
/// Blocks of their own, on the damp ledges beside falls.
pub const SPRAY_FERN: u16 = 70;
pub const ROCK_TUFT: u16 = 71;
pub const CASCADE_MOSS: u16 = 72;

/// Width, height at its best, how far it sways, by number.
pub const SIZE: [[f64; 3]; 24] = [
    [2.0, 2.9, 1.], [1.0, 0.95, 0.6], [1.15, 1.15, 0.05], [0.95, 0.95, 1.], [1.05, 1.0, 0.55], [1.05, 0.95, 0.],
    [0.95, 0.75, 0.8], [0.9, 0.75, 0.6], [1.25, 1.1, 0.], [1.3, 1.3, 0.05],
    [1.1, 1.35, 0.8], [1.2, 1.5, 0.7], [1.1, 1.4, 0.8], [1.0, 1.35, 1.], [0.7, 0.5, 0.25], [1.15, 1.25, 0.6],
    [0.9, 0.6, 0.6], [0.9, 0.65, 0.6], [1.0, 1.6, 0.35], [1.1, 0.95, 0.9], [1.2, 0.85, 1.],
    [1.1, 0.9, 0.4], [1.0, 0.85, 0.5], [1.15, 0.75, 0.15],
];

/// Three scales of noise and how deep the water is here.
struct Place {
    /// Patches of 5 to 18 blocks.
    a: f64,
    /// Regions of about 60.
    b: f64,
    fleck: f64,
    deep: f64,
    speed: f64,
}

fn place(o: &Col, n: &Noise, x: f64, z: f64, level: f64, y: f64) -> Place {
    let fleck = n.n2(x * 0.31 + 5., z * 0.31 - 17.);
    Place { a: n.n2(x * 0.052 + 31., z * 0.052 - 6.) + 0.10 * fleck, b: n.n2(x * 0.0135 - 12., z * 0.0135 + 44.), fleck, deep: level - y, speed: (o.fx * o.fx + o.fz * o.fz).sqrt() }
}

/// Level of the water that covers this height, if there is any.
pub fn level(o: &Col, y: f64) -> Option<f64> {
    if o.wl >= 0. {
        return (y < o.wl).then_some(o.wl);
    }
    (y < SEA - 0.45).then_some(SEA - 0.12)
}

/// A warm, sheltered and shallow piece of the sea.
fn lagoon(o: &Col, n: &Noise, x: f64, z: f64, deep: f64) -> bool {
    o.t > 0.22 && deep < 11. && n.n2(x * 0.0034 + 7., z * 0.0034 + 3.) > -0.22
}

/// The bed at this height, for places that are not too steep.
pub fn bed(o: &Col, n: &Noise, x: f64, y: f64, z: f64) -> Option<u16> {
    let level = level(o, y)?;
    let p = place(o, n, x, z, level, y);
    Some(if o.wl >= 0. {
        if p.speed > 0.05 || o.foam > 0.05 { river(o, &p) } else { lake(o, &p) }
    } else if o.land >= 0.98 {
        pool(o, &p)
    } else if lagoon(o, n, x, z, p.deep) {
        // rubble lies around the reefs, pale sand between them, gravel in the channels
        if p.b > 0.34 && p.deep > 2. {
            TURQUOISE
        } else if p.a > 0.30 {
            if p.deep > 1.5 { LIME } else { RUBBLE }
        } else if p.a > 0.17 {
            RUBBLE
        } else {
            PEARL
        }
    } else {
        ocean(o, &p)
    })
}

fn river(o: &Col, p: &Place) -> u16 {
    if o.fall != 0. {
        return GRANITE;
    }
    if o.foam > 0.5 {
        return if p.deep > 1.3 { PLUNGE_GRIT } else { GRANITE };
    }
    if o.foam > 0.2 {
        return if p.a > 0.05 && o.moisture > 0.45 && o.t > -0.4 { MOSS_COBBLES } else { PEBBLES };
    }
    let red = matches!(o.surface_bio, 4 | 5 | 25 | 30) || o.surface_bio == BADLANDS;
    if p.speed > 1.5 {
        return if p.a > 0.28 { if red { OCHRE } else { SLATE_BED } } else { PEBBLES };
    }
    // the outer side of a bend and hollows behind stones gather finer stuff
    if p.a < -0.24 {
        return if red { RED_CLAY } else { SLATE_BED };
    }
    if p.a > 0.24 { OCHRE } else if o.edge > 2.2 && p.speed > 1. { PEBBLES } else { RIPPLE }
}

fn lake(o: &Col, p: &Place) -> u16 {
    if o.t < -0.27 || o.mm > 0.26 {
        return if p.deep > 3.4 && p.a > -0.1 { BLUE_CLAY } else if p.a > 0.34 { REED_SAND } else { GLACIAL };
    }
    if p.deep < 1.7 + 0.5 * p.fleck {
        return if p.a > 0.22 && o.moisture > 0.5 { PEAT } else { REED_SAND };
    }
    if p.deep < 3.6 + 0.8 * p.fleck {
        // leaves sink where trees stand
        return if p.a > 0.24 && o.hu > 0. { LITTER } else if p.a < -0.34 { POND_MOSS } else if p.a < -0.18 { PEAT } else { REED_SAND };
    }
    if p.a > 0.34 { PEAT } else if p.a > 0.02 { BLUE_CLAY } else { REED_SAND }
}

/// The pools of the marsh, of Glassroot and of other low land, which stand at the level of the sea.
fn pool(o: &Col, p: &Place) -> u16 {
    match o.surface_bio {
        // the basin keeps its dark stone and pale clay
        24 => if p.a > 0.10 { BLUE_CLAY } else { SLATE_BED },
        MARSH => if p.a > 0.14 { LITTER } else if p.a < -0.2 { POND_MOSS } else { PEAT },
        _ if o.t < -0.27 => GLACIAL,
        _ => lake(o, p),
    }
}

fn ocean(o: &Col, p: &Place) -> u16 {
    let cold = o.t < -0.18;
    let shelf = 15. + 3. * p.fleck + 5. * p.b;
    if p.deep > shelf + 9. {
        return if p.b > 0.42 && p.a > 0.12 { IRON_LAVA } else if p.a > 0.44 { BASALT } else { SILT };
    }
    if p.deep > shelf {
        return if p.a > 0.24 { BASALT } else if p.a < -0.12 { SILT } else { SHELL_GRIT };
    }
    // stretches of rocky shelf between long stretches of sand
    if p.b > if cold { 0.02 } else { 0.20 } && p.deep > 1.8 {
        return if p.a > 0.02 && !cold { REEF } else if p.a > -0.26 { BASALT } else { SHELL_GRIT };
    }
    if p.a > 0.30 { SHELL_GRIT } else { DUNE }
}

/// The plant in the lowest cell of water over a bed, 0 for none. cells: how many cells of water there are.
pub fn weed(o: &Col, n: &Noise, bed: u16, x: i32, y: f64, z: i32, cells: i32) -> u16 {
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    let Some(level) = level(o, y) else { return 0 };
    let p = place(o, n, fx, fz, level, y);
    let (roll, kind) = (n.hash(x, z, 871), n.hash(x, z, 877));
    // colonies with open bed between them
    let colony = n.n2(fx * 0.071 + 90., fz * 0.071 - 40.) + 0.35 * n.n2(fx * 0.021 - 3., fz * 0.021 + 8.);
    let thick = |low: f64, high: f64| {
        let k = ((colony + 0.12) / 0.5).clamp(0., 1.);
        low + (high - low) * k * k * (3. - 2. * k)
    };
    let yes = |v: u16, chance: f64| if roll < chance { v } else { 0 };
    if o.wl >= 0. && (p.speed > 0.05 || o.foam > 0.05) {
        // the middle of a fast reach stays clear, and so does the place where a fall lands
        if o.foam > 0.45 || o.fall != 0. {
            return 0;
        }
        return match bed {
            MOSS_COBBLES | GRANITE | SLATE_BED => yes(STREAM_MOSS, thick(0.06, 0.42)),
            _ if p.speed > 1.6 && o.edge > 1.7 => yes(CURRENT, thick(0., 0.14)),
            _ if p.speed > 1.1 => yes(if kind < 0.7 { CURRENT } else { CROWFOOT }, thick(0.01, 0.34)),
            _ if o.edge < 1.3 && p.deep < 1.5 => yes(if kind < 0.55 { SLENDER } else { STARWORT }, thick(0.03, 0.36)),
            _ => yes(if kind < 0.5 { STARWORT } else { CROWFOOT }, thick(0.02, 0.28)),
        };
    }
    if o.wl >= 0. || o.land >= 0.98 {
        if bed == GLACIAL {
            return yes(QUILLWORT, thick(0., 0.20));
        }
        if p.deep < 1.5 {
            return yes(if kind < 0.45 { QUILLWORT } else if kind < 0.72 { TAPE } else { SLENDER }, thick(0.04, 0.34));
        }
        if p.deep < 4.2 {
            let v = pick_between(p.b + 0.25 * (kind - 0.5), &[(-0.12, TAPE), (0.12, PONDWEED), (0.27, HORNWORT), (0.42, MILFOIL)], PURPLE);
            return yes(v, thick(0.03, 0.46));
        }
        return if p.deep < 8. { yes(if kind < 0.6 { HORNWORT } else { MILFOIL }, thick(0., 0.20)) } else { 0 };
    }
    if cells < 2 {
        return 0;
    }
    if lagoon(o, n, fx, fz, p.deep) {
        return match bed {
            RUBBLE | LIME if p.deep > 1.9 => yes(if kind < 0.48 { STAGHORN } else if kind < 0.78 { PINK_FAN } else { LETTUCE }, thick(0.07, 0.44)),
            RUBBLE | LIME => yes(LETTUCE, thick(0.02, 0.2)),
            TURQUOISE => yes(LETTUCE, thick(0., 0.10)),
            _ => yes(TURTLE, thick(0., 0.58)),
        };
    }
    match bed {
        REEF if p.deep < 17. => yes(if kind < 0.34 { SEA_FAN } else if kind < 0.6 { VIOLET } else if kind < 0.8 { DULSE } else { WRACK }, thick(0.06, 0.42)),
        BASALT if p.deep < 19. => {
            let forest = p.deep > 4.;
            yes(if forest && kind < 0.66 { KELP } else if kind < 0.84 { WRACK } else { DULSE }, thick(0.03, if forest { 0.34 } else { 0.28 }))
        }
        SHELL_GRIT if p.deep < 12. && o.t > -0.4 => yes(if kind < 0.5 { EELGRASS } else { WRACK }, thick(0., 0.12)),
        DUNE if p.deep < 9. && p.deep > 1.6 && o.t > -0.4 => yes(EELGRASS, thick(0., 0.50)),
        _ => 0,
    }
}

/// What grows on damp ground beside a fall; near: 1 at the fall, 0 where its spray ends.
pub fn spray(n: &Noise, x: i32, z: i32, near: f64, rock: bool) -> u16 {
    if n.hash(x, z, 883) > 0.16 + 0.44 * near {
        return 0;
    }
    let k = n.hash(x, z, 887);
    if rock {
        if k < 0.62 { CASCADE_MOSS } else if k < 0.84 { ROCK_TUFT } else { SPRAY_FERN }
    } else if k < 0.60 {
        SPRAY_FERN
    } else if k < 0.82 {
        ROCK_TUFT
    } else {
        CASCADE_MOSS
    }
}
