//! Where woods stand and how damp the ground is: the parts of Ecology.java that belong to a place.
use crate::land::{SEA, Style, clamp, lerp};
use crate::noise::ss;
use crate::world::Col;

const MARSH: i32 = 14;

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
