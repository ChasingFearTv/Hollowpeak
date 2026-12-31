//! The village of the lizard folk under the ground: a round cavern with water in its middle, terraces, a road along the wall, and an arch
//! on the grass far above. Deepwell.java does the same: change both.
use super::blueprint::spin;
use super::facts::{at, sh};
use super::ids::Place as Type;
use super::ids::*;
use super::lair::cube;
use super::place::{Draft, Site};
use super::plan::{Gen, Plan};
use crate::exact::{atan2, cos, hypot, pow, sin};
use crate::gen_rng::Rng;
use crate::grove::round;
use crate::world::Cell;
use std::collections::HashMap;
use std::f64::consts::PI;

pub const CELL: i32 = 1150;
/// How far the arch may lie from the middle of the cavern.
pub const FAR: i32 = 92;
const R: i32 = 30;
const LEDGE: i32 = 4;
const HIGH: i32 = 11;
const DOOR_Y: i32 = 13;
const DEEP: i32 = 37;

impl Gen<'_> {
    /// Kind 10.
    pub fn deepwell(&mut self, k: Cell) -> Option<Plan> {
        self.well_site(k).map(|s| self.build(s))
    }

    fn well_site(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        let mut r = Rng::of((w.n.hash(gx, gz, 860) * 4e9) as i64 as i32);
        let mut best = None;
        let mut bs: f64 = 1e9;
        let far = |v: i32| (R + v) as f64;
        for i in 0..26 {
            let x = ((gx as f64 + 0.1 + 0.8 * r.next()) * CELL as f64) as i32;
            let z = ((gz as f64 + 0.1 + 0.8 * r.next()) * CELL as f64) as i32;
            let (fx, fz) = (x as f64, z as f64);
            let c = *self.column(fx + 0.5, fz + 0.5);
            let h = c.h;
            if h < (SEA + 5) as f64 || h > (SEA + 150) as f64 || c.mm > 0.35 || c.edge < far(14) || x.wrapping_mul(x).wrapping_add(z.wrapping_mul(z)) < 200 * 200 {
                continue;
            }
            if w.near_site(self.m, fx, fz, far(46)) || w.ruins_near(self.m, fx, fz, far(46)) || w.trail_near(self.m, fx, fz, far(20)) || w.stands(self.m, 8, fx, fz, far(60)) || w.stands(self.m, 9, fx, fz, far(60)) || w.stands(self.m, 7, fx, fz, 90.) || !w.dens_near(self.m, fx, fz, far(74), 3).is_empty() {
                continue;
            }
            if self.torn(x, z, R + 120, R as f64 + 34.) {
                continue;
            }
            let (mut lo, mut hi) = (h, h);
            for k in 0..16 {
                for q in [0.5, 1.] {
                    let v = self.column(fx + cos(k as f64 * 0.3927) * R as f64 * q, fz + sin(k as f64 * 0.3927) * R as f64 * q).h;
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
            if lo < (SEA + 3) as f64 || hi - lo > 26. {
                continue;
            }
            // the arch stands where the land is driest and flattest
            for t in 0..4 {
                let d = way(t);
                let (mut low, mut high, mut wet) = (1e9_f64, -1e9_f64, false);
                for k in (R + 14..=74).step_by(6) {
                    for s in [-5, 0, 5] {
                        let c = self.column((x + d[0] * k + d[1] * s) as f64, (z + d[1] * k + d[0] * s) as f64);
                        (low, high) = (low.min(c.h), high.max(c.h));
                        wet |= c.h < SEA as f64 + 2.5 || c.edge < 8.;
                    }
                }
                if wet || high - low > 16. {
                    continue;
                }
                let e = [x + d[0] * 58, z + d[1] * 58];
                let (ex, ez) = (e[0] as f64, e[1] as f64);
                if w.door(self.m, ex, ez, 40.) || w.vaults_near(self.m, ex, ez, 170., 2) || w.stands(self.m, 8, ex, ez, 44.) || w.stands(self.m, 9, ex, ez, 44.) {
                    continue;
                }
                let score = (hi - lo) * 0.06 + (high - low) * 0.16 + i as f64 * 0.05 + r.next() * 0.3;
                if score >= bs || (0..2).any(|k| w.used(k, x, z, R + 6) || w.used(k, e[0], e[1], 22)) {
                    continue;
                }
                bs = score;
                best = Some(Site { x, y: lo.min(h).floor() as i32 - DEEP, z, seed: 0, bio: c.bio, turns: t, kind: Type::Deepwell, names: [0; 4], colors: [0; 2] });
            }
        }
        best.map(|s| self.known(s, &mut r))
    }
}

/// Where +z looks after so many turns.
fn way(turns: i32) -> [i32; 2] {
    let (x, z) = spin(0, 1, turns);
    [x, z]
}

pub fn draw(p: &mut Draft) {
    let (ox, oz) = (p.site.x, p.site.z);
    Deepwell { p, ox, oz, stands: HashMap::new() }.draw();
}

struct Deepwell<'d, 'a, 'g> {
    p: &'d mut Draft<'a, 'g>,
    ox: i32,
    oz: i32,
    /// Where each trade works.
    stands: HashMap<i32, [i32; 4]>,
}

const ROCK: [i32; 4] = [SLATE, SLATE, STONE, SLATE];
const WALL: [i32; 5] = [BR_SLATE, BR_SLATE, SLATE, BR_SLATE, BR_SLATE];
const CREAM: i32 = MARBLE;
fn len(x: f64, z: f64) -> f64 {
    hypot(x, z)
}
fn ceiling(d: f64) -> f64 {
    12.5 + 13. * (0.0_f64).max(1. - pow(d, 2.5)).sqrt()
}
/// The road from the balcony along the east wall down to the ledge: its height at a place, or -99. a: 90 at the balcony, 0 at its end.
fn road(x: f64, z: f64) -> f64 {
    let q = len(x, z);
    let a = atan2(z, x).to_degrees();
    if q < 22. || q > 27.4 || a < 0. || a > 82. {
        return -99.;
    }
    LEDGE as f64 + (DOOR_Y - LEDGE) as f64 * (1.0_f64).min((0.0_f64).max((a - 4.) / 72.))
}
const CX: f64 = 0.;
const CZ: f64 = -14.;
const CR: f64 = 7.4;
fn edge(x: f64, z: f64) -> bool {
    let q = len(x, z);
    q > 26. || q < 23.
}
impl Deepwell<'_, '_, '_> {
    fn n(&self, x: f64, y: f64, z: f64, f: f64) -> f64 {
        self.p.g.w.n.n3((x + self.ox as f64) * f, y * f + 7., (z + self.oz as f64) * f)
    }
    fn h(&self, x: i32, z: i32, s: i32) -> f64 {
        self.p.g.w.n.hash(self.ox + x, self.oz + z, s)
    }
    fn of(&self, x: i32, y: i32, z: i32, mix: &[i32]) -> i32 {
        cube(mix[((mix.len() - 1) as f64).min((0.0_f64).max((self.n(x as f64, y as f64, z as f64, 0.23) * 0.8 + 0.5 + (self.p.g.w.n.hash(self.ox + x + y * 31, self.oz + z - y * 17, 861) - 0.5) * 0.12) * mix.len() as f64)) as i32 as usize])
    }
    fn air(&mut self, x: i32, y: i32, z: i32) -> bool {
        let v = self.p.b.get(x, y, z);
        v == 0 && self.p.b.has(x, y, z) || v & 255 == AIR && self.p.b.has(x, y, z)
    }
    fn firm(&mut self, x: i32, y: i32, z: i32) -> bool {
        let v = self.p.b.get(x, y, z) & 255;
        v != AIR && v != WATER && self.p.f.full(self.p.b.get(x, y, z))
    }
    fn prop(&mut self, x: i32, y: i32, z: i32, id: i32, side: i32) {
        self.p.prop(x, y, z, id, side);
    }
    /// A piece of the lizard folk's own furniture; until it has a model, something of the game's stands in for it.
    fn own(&mut self, x: i32, y: i32, z: i32, d: Thing, side: i32) {
        if self.p.f.ready(d) {
            self.p.b.set(x, y, z, d.voxel(side));
        } else if d.instead() > 0 {
            if self.p.f.prop(d.instead()) {
                self.prop(x, y, z, d.instead(), side);
            } else {
                self.p.b.set(x, y, z, cube(d.instead()));
            }
        }
    }
    /// Where a point lies between the middle (0) and the wall (1).
    fn out(&self, x: f64, z: f64) -> f64 {
        len(x, z) / (R as f64 + self.n(x, 40., z, 0.07) * 3.4)
    }
    /// Floor of the cavern: the free layer above it.
    fn floor(&self, x: i32, z: i32) -> i32 {
        let q = len(x as f64, z as f64);
        let a = atan2(z as f64, x as f64).to_degrees();
        if z > 22 && x.abs() < 6 || q > 21.5 && a > 80. && a < 100. {
            return DOOR_Y;
        }
        let w = road(x as f64, z as f64);
        if w > -50. {
            return (w + 0.001).floor() as i32;
        }
        if a > 100. && a < 128. && q > 21. {
            return if q > 24. { HIGH - 2 } else { 0 };
        }
        if a < 0. && a > -52. && q > 19. || a.abs() > 128. && q > 19. {
            return LEDGE;
        }
        if a <= -52. && a >= -128. && (z as f64) < -21.5 {
            return 3;
        }
        0
    }
    fn hollow(&mut self) {
        let e = R + 7;
        for z in -e..=e {
            for x in -e..=e {
                let d = self.out(x as f64 + 0.0, z as f64);
                if d > 1.22 {
                    continue;
                }
                let f = self.floor(x, z);
                let top = ceiling((1.0_f64).min(d)) + self.n(x as f64, 60., z as f64, 0.16) * 3.0;
                let inside = d < 1.;
                for y in -5..=31_i32 {
                    let m = self.n(x as f64, y as f64, z as f64, 0.14) * 0.07;
                    let open = inside && d + m < 1. && y >= f && (y as f64) < top;
                    if open {
                        self.p.b.set(x, y, z, AIR);
                    } else if d < 1.12 || y < 29 {
                        let shell = d + m < 1.13 && (y as f64) < top + 3.5;
                        if shell {
                            let v1 = if y < f && inside { self.ground(x, y, z, f) } else { self.of(x, y, z, &ROCK) };
                            self.p.b.set(x, y, z, v1);
                        }
                    }
                }
            }
        }
        // half steps, so that the road is easy on tired feet
        for z in 0..=28 {
            for x in 0..=28 {
                let w = road(x as f64, z as f64);
                if w < 0. {
                    continue;
                }
                let f = (w + 0.001).floor() as i32;
                if !self.air(x, f, z) {
                    continue;
                }
                self.p.b.set(x, f - 1, z, cube(if edge(x as f64, z as f64) { CREAM } else { COBBLE }));
                if w - f as f64 >= 0.5 {
                    self.p.b.set(x, f, z, sh(if edge(x as f64, z as f64) { BR_SAND } else { BR_SLATE }, S_SLAB));
                }
            }
        }
        for z in -e..=e {
            for x in -e..=e {
                // parapets where a floor ends high above another
                let f = self.floor(x, z);
                if f < 3 || !self.air(x, f, z) && road(x as f64, z as f64) < 0. {
                    continue;
                }
                let mut brink: bool = false;
                for k in 0..4 {
                    let xx = x + (if k == 0 { 1 } else if k == 1 { -1 } else { 0 });
                    let zz = z + (if k == 2 { 1 } else if k == 3 { -1 } else { 0 });
                    brink |= self.floor(xx, zz) < f - 2 && self.air(xx, f, zz);
                }
                if !brink {
                    continue;
                }
                let w = road(x as f64, z as f64);
                let y = f + (if w - f as f64 >= 0.5 { 1 } else { 0 });
                self.p.b.set(x, f - 1, z, BR_SLATE);
                if y > f {
                    self.p.b.set(x, f, z, BR_SLATE);
                }
                self.p.b.set(x, y, z, sh(BR_SLATE, S_CUBE));
                if (x * 2 + z * 3).rem_euclid(5) == 0 {
                    self.p.b.set(x, y + 1, z, LANTERN);
                } else {
                    self.p.b.set(x, y + 1, z, sh(CREAM, S_SLAB));
                }
            }
        }
    }
    fn ground(&self, x: i32, y: i32, z: i32, f: i32) -> i32 {
        if y < f - 1 {
            return self.of(x, y, z, &ROCK);
        }
        if f == 0 {
            let c = len(x as f64 - CX, z as f64 - CZ);
            // one line of pale stone from the arch to the water, and a ring around the well
            if (x + round(sin(z as f64 * 0.55) * 1.3)).abs() < 1 && z > -6 && z < 17 {
                return CREAM;
            }
            if c > 9.2 && c < 10.3 {
                return CREAM;
            }
            let q = self.n(x as f64, 0., z as f64, 0.11);
            return if q > 0.28 && len(x as f64, z as f64) > 12. { cube(MOSS) } else if self.h(x, z, 862) < 0.16 { COBBLE } else if self.h(x, z, 862) < 0.24 { cube(SLATE) } else { BR_SLATE };
        }
        if self.h(x, z, 863) < 0.2 { BR_MOSSY } else if self.n(x as f64, 3., z as f64, 0.15) > 0.22 { cube(MOSS) } else { COBBLE }
    }
    fn way_in(&mut self) {
        let d = way(self.p.site.turns);
        let mut y = DOOR_Y;
        let mut z = R - 3;
        let mut flat: i32 = 5;
        let mut done: bool = false;
        let mut steps = [[0; 3]; 80];
        let mut k: i32 = 0;
        while z < FAR - 8 && !done {
            steps[k as usize] = [z, y, if flat > 0 { 0 } else { 1 }];
            k += 1;
            let land = self.p.g.column((self.ox + d[0] * z) as f64 + 0.5, (self.oz + d[1] * z) as f64 + 0.5).h;
            if flat <= 0 {
                y += 1;
                if (k - 5) % 9 == 0 {
                    flat = 3;
                }
            } else {
                flat -= 1;
            }
            done = (self.p.top + y) as f64 >= (land + 0.5).floor() && z > R + 8;
            z += 1;
        }
        let end = k;
        for i in 0..end {
            let zz = steps[i as usize][0];
            let yy = steps[i as usize][1];
            let stair = steps[i as usize][2] == 1;
            let land = self.p.g.column((self.ox + d[0] * zz) as f64 + 0.5, (self.oz + d[1] * zz) as f64 + 0.5).h - self.p.top as f64;
            let open = (yy + 5) as f64 > land;
            for x in -4..=4_i32 {
                for q in yy - 2..=yy + 6 {
                    let ax = x.abs();
                    let inside = q >= yy && ax < 3 && q < yy + (if ax == 2 { 4 } else { 5 });
                    if inside {
                        self.p.b.set(x, q, zz, AIR);
                    } else if zz < R && self.out(x as f64, zz as f64) < 1. && q >= yy {
                        continue;
                    } else if q < yy {
                        let v2 = if ax == 3 { BR_SLATE } else { self.of(x, q, zz, &[COBBLE, BR_SLATE]) };
                        self.p.b.set(x, q, zz, v2);
                    } else if q as f64 > land + (if open { 1. } else { 0. }) && ax != 3 {
                        continue;
                    } else if q as f64 > land + 1. {
                        continue;
                    } else if ax == 3 || q == yy + 4 || q == yy + 5 {
                        let v3 = if q == yy + 2 && (zz + x) % 4 & 3 < 2 || q == yy + 1 && zz.rem_euclid(4) == 1 { CREAM } else { self.of(x, q, zz, &WALL) };
                        self.p.b.set(x, q, zz, v3);
                    } else if ax == 4 {
                        let v4 = self.of(x, q, zz, &ROCK);
                        self.p.b.set(x, q, zz, v4);
                    }
                }
            }
            if stair {
                for x in -2..=2_i32 {
                    self.p.b.set(x, yy, zz, sh(if x == 0 { CREAM } else { BR_SLATE }, S_STAIR + 2));
                }
            }
            if i % 6 == 3 {
                for s in (-1..=1).step_by(2) {
                    if ((yy + 2) as f64) < land + 1. {
                        self.p.b.set(s * 3, yy + 2, zz, LAMP);
                    }
                }
            }
        }
        // the arch of the five stones
        let zz = steps[(end - 1) as usize][0] + 2;
        let mut yy = steps[(end - 1) as usize][1] + steps[(end - 1) as usize][2];
        let mut b = std::mem::take(&mut self.p.arch);
        self.p.arch_y = yy;
        let y0 = yy;
        yy = 0;
        let stones = [M_COPPER, CAPFLESH, SAPPHIRE, AMBER, RUNESTONE];
        for q in zz - 1..=zz + 4 {
            for x in -4..=4_i32 {
                b.set(x, yy - 1, q, if x.abs() == 0 { CREAM } else if self.h(x, q, 864) < 0.3 { BR_MOSSY } else { COBBLE });
                for up in 0..6 {
                    b.set(x, yy + up, q, AIR);
                }
            }
        }
        for x in -4..=4_i32 {
            for q in 0..8 {
                let e = len(x as f64, (0.0_f64).max(q as f64 - 2.4) * 0.95);
                if e < 3.1 || e > 4.6 {
                    continue;
                }
                for t in 0..2 {
                    b.set(x, yy + q, zz + t, if e > 4.1 { BR_SLATE } else if x + q & 1 == 0 && q > 0 { CREAM } else { BR_SLATE });
                }
            }
        }
        for i in 0..5 {
            b.set(i - 2, yy + (if i == 0 || i == 4 { 5 } else { 6 }), zz + 1, cube(stones[i as usize]));
        }
        for s in (-1..=1).step_by(2) {
            b.set(s * 4, yy, zz + 3, BR_SLATE);
            b.set(s * 4, yy + 1, zz + 3, LANTERN);
            b.set(s * 5, yy, zz + 2, at(prop::SHRUB, 3, 0));
            b.set(s * 5, yy - 1, zz + 2, BR_MOSSY);
        }
        // a short way leads from the forecourt onto the land, up or down as the land wants it
        let mut ll: i32 = 0;
        let mut q1 = zz + 5;
        let mut calm: i32 = 0;
        {
            while q1 < zz + 24 && calm < 3 {
                let mut sum: f64 = 0.;
                for x in -2..=2_i32 {
                    sum += self.p.g.column((self.ox + d[0] * q1 + d[1] * x) as f64 + 0.5, (self.oz + d[1] * q1 + d[0] * x) as f64 + 0.5).h;
                }
                let hh = (sum / 5.).floor() as i32 - self.p.top - y0;
                let to = if calm == 0 && (q1 - zz) % 2 == 1 { (hh - ll).signum() } else { 0 };
                calm = if hh == ll && to == 0 { calm + 1 } else { 0 };
                for x in -3..=3_i32 {
                    let rim = x.abs() == 3;
                    let land = self.p.g.column((self.ox + d[0] * q1 + d[1] * x) as f64 + 0.5, (self.oz + d[1] * q1 + d[0] * x) as f64 + 0.5).h.floor() as i32 - self.p.top - y0;
                    let base = if to > 0 { ll } else { ll + to };
                    if rim {
                        if land < base {
                            for v in land..base {
                                b.set(x, v, q1, BR_SLATE);
                            }
                        } else {
                            for v in base + 1..base + 6 {
                                b.set(x, v, q1, AIR);
                            }
                        }
                        if land > base {
                            b.set(x, base, q1, sh(BR_SLATE, S_SLAB));
                        }
                        continue;
                    }
                    for v in land.min(base - 1)..base - 1 {
                        b.set(x, v, q1, COBBLE);
                    }
                    b.set(x, base - 1, q1, if x == 0 { CREAM } else if self.h(x, q1, 864) < 0.3 + calm as f64 * 0.2 { BR_MOSSY } else { COBBLE });
                    for v in base..base + 6 {
                        b.set(x, v, q1, AIR);
                    }
                    if to != 0 {
                        b.set(x, base, q1, sh(if x == 0 { CREAM } else { BR_SLATE }, S_STAIR + (if to > 0 { 2 } else { 3 })));
                    }
                }
                ll += to;
                q1 += 1;
            }
        }
        self.p.arch = b;
        self.p.gate0 = Some([0, y0 + ll, q1]);
    }
    /// A round house of black stone with a stepped band of cream. The door looks along dx, dz.
    fn dome(&mut self, cx: i32, cy: i32, cz: i32, q: f64, dx: i32, dz: i32, dye: i32) {
        let e = q as i32 + 1;
        {
            let mut y: i32 = -1;
            while (y as f64) <= q + 1. {
                for z in -e..=e {
                    for x in -e..=e {
                        let up = (0_i32).max(y - 2) as f64 * 1.15;
                        let d = ((x * x + z * z) as f64 + up * up).sqrt();
                        if d > q + 0.35 {
                            continue;
                        }
                        let xx = cx + x;
                        let yy = cy + y;
                        let zz = cz + z;
                        if y < 0 {
                            self.p.b.set(xx, yy, zz, if len(x as f64, z as f64) < 1.6 { CREAM } else { P_PINE });
                            continue;
                        }
                        let wall = d > q - 0.75;
                        let side = if dx != 0 { z } else { x };
                        let front = x * dx + z * dz;
                        if front > 0 && side.abs() <= 1 && y < (if side == 0 { 4 } else { 3 }) {
                            self.p.b.set(xx, yy, zz, AIR);
                            continue;
                        }
                        if !wall {
                            self.p.b.set(xx, yy, zz, AIR);
                            continue;
                        }
                        let win = y == 1 && (side.abs() - (q * 0.72) as i32).abs() < 1 && front > 0;
                        let a = round(atan2(z as f64, x as f64) * q);
                        let v1 = if win { LAMP } else { if y == 2 + (if a.rem_euclid(6) < 2 { 1 } else if a.rem_euclid(6) < 4 { 0 } else { 1 }) { CREAM } else if y as f64 > q - 1. { BR_SLATE } else { self.of(xx, yy, zz, &WALL) } };
                        self.p.b.set(xx, yy, zz, v1);
                    }
                }
                y += 1;
            }
        }
        let fx = cx + dx * (q as i32 + 1);
        let fz = cz + dz * (q as i32 + 1);
        self.p.b.set(fx, cy - 1, fz, CREAM);
        for s in (-1..=1).step_by(2) {
            let xx = fx + (if dx != 0 { 0 } else { s * 2 });
            let zz = fz + (if dx != 0 { s * 2 } else { 0 });
            if self.p.b.has(xx, cy, zz) && self.air(xx, cy, zz) && self.floor(xx + dx * 3, zz + dz * 3) == cy {
                self.prop(xx, cy, zz, prop::VASES, if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 });
            }
        }
        let side = if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 };
        self.p.b.set(cx, cy + q as i32 - 1, cz, at(prop::CHAIN, side, 0));
        self.p.b.set(cx, cy + q as i32 - 2, cz, LANTERN);
        self.p.b.set(cx, cy, cz, at(prop::RUG, side, dye));
    }
    /// Furnishes a round house for two: beds at the back, shelves beside the door. l: their trades.
    fn home(&mut self, cx: i32, cy: i32, cz: i32, dx: i32, dz: i32, dye: i32, work: &[[i32; 4]], l: &[Job]) {
        self.dome(cx, cy, cz, 4.4, dx, dz, dye);
        let side = if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 };
        for i in 0..2 {
            let s = if i == 0 { 1 } else { -1 };
            let bx = cx - dx * 2 + (if dx != 0 { 0 } else { s * 2 });
            let bz = cz - dz * 2 + (if dx != 0 { s * 2 } else { 0 });
            if self.p.f.ready(Thing::Bed) {
                self.p.b.set(bx, cy, bz, Thing::Bed.voxel(side));
            } else {
                self.p.b.set(bx, cy, bz, BED);
            }
            let sx = cx - dx * 1 + (if dx != 0 { 0 } else { s });
            let sz = cz - dz * 1 + (if dx != 0 { s } else { 0 });
            if i < l.len() as i32 {
                let w = work[i as usize];
                self.p.lives(l[i as usize], sx, cy, sz, w[0], w[1], w[2], w[3]);
            }
        }
        let xx = cx - dx * 3;
        let zz = cz - dz * 3;
        self.own(xx, cy, zz, Thing::Chest, side);
        let ax = cx + dx * 2 + (if dx != 0 { 0 } else { 2 });
        let az = cz + dz * 2 + (if dx != 0 { 2 } else { 0 });
        self.own(ax, cy, az, Thing::Pantry, side);
        self.own(cx + dx * 2 - (if dx != 0 { 0 } else { 2 }), cy, cz + dz * 2 - (if dx != 0 { 2 } else { 0 }), Thing::Chair, side ^ 1);
    }
    /// Steps between two floors, w wide on either side of the line, going up along dx, dz.
    fn steps(&mut self, x: i32, z: i32, y0: i32, y1: i32, dx: i32, dz: i32, w: i32) {
        for i in 0..y1 - y0 {
            for s in -w..=w {
                let xx = x + dx * i + (if dx != 0 { 0 } else { s });
                let zz = z + dz * i + (if dx != 0 { s } else { 0 });
                let y = y0 + i;
                for q in y0 - 1..y {
                    self.p.b.set(xx, q, zz, BR_SLATE);
                }
                self.p.b.set(xx, y, zz, sh(if s.abs() == w { CREAM } else { BR_SLATE }, S_STAIR + (if dx > 0 { 0 } else if dx < 0 { 1 } else if dz > 0 { 2 } else { 3 })));
                for q in 1..5 {
                    self.p.b.set(xx, y + q, zz, AIR);
                }
            }
        }
    }
    /// A floor at the height of the ledge with nothing standing on it, as far out as far.
    fn deck(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, far: f64) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                if len(x as f64, z as f64) < far {
                    self.p.b.set(x, LEDGE - 1, z, if x + z & 3 == 0 { CREAM } else { BR_SLATE });
                    for y in 0..5 {
                        self.p.b.set(x, LEDGE + y, z, AIR);
                    }
                }
            }
        }
    }
    /// A parapet at the edge of a deck.
    fn rail(&mut self, x: i32, z: i32) {
        self.p.b.set(x, LEDGE - 1, z, BR_SLATE);
        self.p.b.set(x, LEDGE, z, sh(BR_SLATE, S_CUBE));
        self.p.b.set(x, LEDGE + 1, z, if (x * 2 + z * 3).rem_euclid(5) == 0 { LANTERN } else { sh(CREAM, S_SLAB) });
    }
    fn spring(&mut self) {
        for z in -24..=-4_i32 {
            for x in -11..=11_i32 {
                let d = len(x as f64 - CX, z as f64 - CZ);
                if d > CR + 1.1 {
                    continue;
                }
                if d > CR {
                    self.p.b.set(x, -1, z, BR_SLATE);
                    let a = round(atan2(z as f64 - CZ, x as f64 - CX) * CR);
                    self.p.b.set(x, 0, z, if a.rem_euclid(4) == 1 { SAPPHIRE | PLACED } else if a.rem_euclid(2) == 0 { CREAM } else { BR_SLATE });
                    self.p.b.set(x, 1, z, sh(if a.rem_euclid(3) == 0 { BR_SLATE } else { CREAM }, S_SLAB));
                    if !self.air(x, 2, z) {
                        for y in 2..6 {
                            self.p.b.set(x, y, z, AIR);
                        }
                    }
                    continue;
                }
                for y in -3..=0_i32 {
                    self.p.b.set(x, y, z, if y == -3 { if d < 3. { cube(LUMINITE) } else { BR_SLATE } } else { WATER });
                }
                for y in 1..8 {
                    self.p.b.set(x, y, z, AIR);
                }
            }
        }
        // the fall: out of the rock high above, over two ledges, into the well
        let top: i32 = 17;
        for y in 1..=top {
            let back = if y > 11 { -26 } else if y > 6 { -24 } else { -22 };
            for x in -4..=4_i32 {
                for z in -30..=back + 2 {
                    let ax = x.abs();
                    if z <= back - 1 {
                        let v1 = self.of(x, y, z, &ROCK);
                        self.p.b.set(x, y, z, v1);
                    } else if z == back {
                        let v2 = if ax < 3 { WATER } else { self.of(x, y, z, &[SLATE, MOSS, SLATE]) };
                        self.p.b.set(x, y, z, v2);
                    } else if ax < 4 && y > 1 {
                        self.p.b.set(x, y, z, AIR);
                    }
                }
            }
            if y == 11 || y == 6 {
                for x in -2..=2_i32 {
                    self.p.b.set(x, y, back - 1, WATER);
                    let v3 = self.of(x, y, back, &ROCK);
                    self.p.b.set(x, y, back - 2, v3);
                }
            }
        }
        for x in -2..=2_i32 {
            for z in -21..=-20_i32 {
                self.p.b.set(x, 0, z, WATER);
            }
        }
        for y in (2..=top).step_by(3) {
            for s in (-1..=1).step_by(2) {
                let back = if y > 11 { -26 } else if y > 6 { -24 } else { -22 };
                self.p.b.set(s * 3, y, back, cube(LUMINITE));
                self.p.b.set(s, y, back - 1, cube(LUMINITE));
            }
        }
        for s in (-1..=1).step_by(2) {
            self.p.b.set(s * 4, 1, -21, CRYSTAL_CYAN);
            self.p.b.set(s * 5, 0, -21, CRYSTAL_CYAN);
        }
        self.p.fall0 = Some([0., 1., -21., 0.]);
        // a runnel leads what the well does not need to the warm pool
        for i in 0..=14 {
            let x = -7 - i / 2;
            let z = -11 + i;
            self.p.b.set(x, -1, z, WATER);
            self.p.b.set(x, -2, z, BR_SLATE);
            self.p.b.set(x + 1, -1, z, if i % 5 == 2 { sh(BR_SLATE, S_SLAB_TOP) } else { WATER });
            self.p.b.set(x + 1, -2, z, BR_SLATE);
            self.p.b.set(x, 0, z, AIR);
            self.p.b.set(x + 1, 0, z, AIR);
        }
        for z in 1..=11 {
            for x in -18..=-8_i32 {
                let d = len((x + 13) as f64 / 4.6, (z - 6) as f64 / 3.9) + self.n(x as f64, 5., z as f64, 0.3) * 0.12;
                if d > 1.24 {
                    continue;
                }
                self.p.b.set(x, 0, z, AIR);
                if d > 1. {
                    self.p.b.set(x, -1, z, if x + z & 1 == 0 { CREAM } else { BR_SLATE });
                    continue;
                }
                let k = if d < 0.7 { 2 } else { 1 };
                for y in 1..=k {
                    self.p.b.set(x, -y, z, WATER);
                }
                self.p.b.set(x, -k - 1, z, if d < 0.4 { cube(LUMINITE) } else { COBBLE });
            }
        }
        // copper pipes along the wall
        for s in (-1..=1).step_by(2) {
            for x in 5..=12 {
                self.pipe(s * x, 8, -23 + (0_i32).max(x - 8), 1);
            }
            for y in 1..8 {
                self.pipe(s * 5, y, -23, 0);
            }
        }
    }
    fn pipe(&mut self, x: i32, y: i32, z: i32, way: i32) {
        if self.firm(x, y, z) && y > 1 {
            // sunk into the rock
            return;
        }
        self.p.b.set(x, y, z, sh(M_COPPER, S_ROUND + way));
    }
    fn market(&mut self) {
        self.stall(-7, 16, 1, 4, Job::Tender);
        self.stall(8, 15, 0, 7, Job::Keeper);
        // the sitting room of the village: open to all sides, one step up
        for z in -4..=6_i32 {
            for x in 8..=18 {
                let d = len((x - 13) as f64, (z - 1) as f64);
                if d > 5.4 {
                    continue;
                }
                self.p.b.set(x, 0, z, if d > 4.5 { sh(CREAM, S_SLAB) } else { sh(BR_SLATE, S_SLAB) });
            }
        }
        // furniture stands on half steps: the floor under it is whole
        for z in -3..=5_i32 {
            for x in 9..=17 {
                if len((x - 13) as f64, (z - 1) as f64) <= 4.4 {
                    self.p.b.set(x, 0, z, if ((x - 13).abs() + (z - 1).abs()) % 3 == 0 { CREAM } else { P_PINE });
                }
            }
        }
        self.own(13, 1, 1, Thing::Table, 3);
        for k in 0..4 {
            let dx = if k == 0 { 1 } else if k == 1 { -1 } else { 0 };
            let dz = if k == 2 { 1 } else if k == 3 { -1 } else { 0 };
            self.own(13 + dx * 2, 1, 1 + dz * 2, Thing::Chair, k ^ 1);
        }
        for q in [[10, 4], [16, 4], [16, -2], [10, -2]] {
            self.p.b.set(q[0], 1, q[1], sh(BR_SLATE, S_PILLAR));
            self.p.b.set(q[0], 2, q[1], sh(BR_SLATE, S_PILLAR));
            self.p.b.set(q[0], 3, q[1], LANTERN);
        }
        self.prop(13, 1, 4, prop::SHRUB, 3);
    }
    /// A stall with an awning; side: where its front looks (0 to -x, 1 to +x).
    fn stall(&mut self, x: i32, z: i32, side: i32, dye: i32, who: Job) {
        let f = if side == 1 { 1 } else { -1 };
        for q in -2..=2_i32 {
            self.p.b.set(x + f, 0, z + q, if q == 2 { P_PINE } else if q.abs() == 2 { P_PINE } else { sh(P_PINE, S_SLAB_TOP) });
            for k in -1..=2_i32 {
                let xx = x + f * k;
                let cloth = if q & 1 == 0 { if dye == 4 { ROOF_TEAL } else { WOOL_RED } } else { WOOL };
                self.p.b.set(xx, if k == 2 { 3 } else { 4 }, z + q, sh(cloth, if k == 2 { S_SLAB_TOP } else { S_SLAB }));
            }
        }
        for s in (-2..=2).step_by(4) {
            for y in 0..4 {
                self.p.b.set(x - f, y, z + s, sh(LOG_PINE, S_FENCE));
                if y > 0 {
                    self.p.b.set(x + f, y, z + s, sh(LOG_PINE, S_FENCE));
                }
            }
        }
        self.prop(x + f, 1, z - 1, if dye == 4 { prop::GOODS } else { prop::VASES }, side);
        self.prop(x + f, 1, z + 1, if dye == 4 { prop::BREAD } else { prop::CANDLES }, side);
        if dye == 4 {
            self.p.b.set(x + f, 1, z, GLOWCAP);
        } else {
            self.p.b.set(x + f, 1, z, LANTERN);
        }
        self.own(x - f, 0, z + 1, if dye == 4 { Thing::Stall } else { Thing::Beads }, side);
        self.prop(x - f, 0, z - 1, prop::CRATE, side);
        self.stands.insert(who as i32, [x, 0, z, side]);
    }
    /// Under the balcony: the mason at the block, the potter at the kiln, and air for both.
    fn workshop(&mut self) {
        for z in 17..=28 {
            for x in -10..=10_i32 {
                let q = x.abs() as f64 / 9.6;
                let up = 7. - q * q * 3.2 + self.n(x as f64, 2., z as f64, 0.3) * 0.8;
                if q > 1. || z as f64 > 27.5 - q * 3. {
                    continue;
                }
                {
                    let mut y: i32 = 0;
                    while (y as f64) < up {
                        self.p.b.set(x, y, z, AIR);
                        y += 1;
                    }
                }
                let v1 = if self.h(x, z, 865) < 0.3 { BR_CLAY } else { COBBLE };
                self.p.b.set(x, -1, z, v1);
            }
        }
        for x in -9..=9_i32 {
            for y in 0..9 {
                let e = len(x as f64 / 9.0, (0.0_f64).max(y as f64 - 1.5) / 6.4);
                if e > 0.98 && e < 1.25 && y < DOOR_Y - 2 {
                    self.p.b.set(x, y, 20, if x + y & 3 < 2 { CREAM } else { BR_SLATE });
                    self.p.b.set(x, y, 21, BR_SLATE);
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            self.p.b.set(s * 3, 0, 21, sh(BR_SLATE, S_PILLAR));
            for y in 1..7 {
                if self.air(s * 3, y, 21) {
                    self.p.b.set(s * 3, y, 21, sh(BR_SLATE, S_PILLAR));
                }
            }
        }
        self.own(-5, 0, 25, Thing::Block, 2);
        self.prop(-7, 0, 24, prop::GRINDSTONE, 1);
        self.p.b.set(-8, 0, 23, cube(SLATE));
        self.p.b.set(-8, 1, 23, sh(SLATE, S_SLAB));
        self.p.b.set(-7, 0, 26, COBBLE);
        self.prop(-3, 0, 26, prop::RACK, 2);
        self.stands.insert(Job::Hewer as i32, [-5, 0, 23, 3]);
        for y in 0..3 {
            for z in 25..=27 {
                for x in 4..=6 {
                    let inside = x == 5 && z < 27 && y < 2;
                    if !self.p.f.ready(Thing::Kiln) {
                        self.p.b.set(x, y, z, if inside { if z == 25 { AIR } else { cube(EMBERITE) } } else if y == 2 && (x != 5 || z != 26) { sh(BR_CLAY, S_SLAB) } else { BR_CLAY });
                    }
                }
            }
        }
        if self.p.f.ready(Thing::Kiln) {
            self.own(5, 0, 26, Thing::Kiln, 2);
        } else {
            self.p.b.set(5, 1, 26, FURNACE);
        }
        self.own(5, if self.p.f.ready(Thing::Kiln) { 2 } else { 3 }, 26, Thing::Vent, 2);
        self.prop(7, 0, 23, prop::WHEEL, 0);
        self.prop(3, 0, 27, prop::VASES, 2);
        self.prop(8, 0, 22, prop::VASES, 0);
        self.own(1, 0, 26, Thing::Basin, 2);
        self.stands.insert(Job::Kilner as i32, [5, 0, 23, 3]);
        self.p.b.set(0, 5, 24, at(prop::CHAIN, 3, 0));
        self.p.b.set(0, 4, 24, LANTERN);
        self.own(-1, 6, 21, Thing::Chimes, 2);
        for s in (-1..=1).step_by(2) {
            self.own(s * 6, 4, 23, Thing::Lamp, 2);
            {
                let mut y: i32 = 5;
                while y < 8 && self.air(s * 6, y, 23) {
                    self.p.b.set(s * 6, y, 23, at(prop::CHAIN, 3, 0));
                    y += 1;
                }
            }
        }
    }
    /// The damp alcove under the road, where the light is grown.
    fn nursery(&mut self) {
        for z in 6..=21 {
            for x in 12..=27 {
                let q = len(x as f64, z as f64);
                let a = atan2(z as f64, x as f64).to_degrees();
                if q < 17.5 || q > 26.5 || a < 22. || a > 58. {
                    continue;
                }
                let w = road(x as f64, z as f64);
                let up = (5.2_f64).min((if w > -50. { w } else { 9. }) - 2.4) - (a - 40.).abs() * 0.08 + self.n(x as f64, 8., z as f64, 0.3) * 0.7;
                {
                    let mut y: i32 = 0;
                    while (y as f64) < up {
                        self.p.b.set(x, y, z, AIR);
                        y += 1;
                    }
                }
                if q > 19. {
                    let v1 = if self.h(x, z, 866) < 0.5 { cube(MOSS) } else { cube(DIRT) };
                    self.p.b.set(x, -1, z, v1);
                    if self.p.b.get(x, 0, z) == 0 || self.air(x, 0, z) {
                        let k = self.h(x, z, 867);
                        if k < 0.06 {
                            self.p.b.set(x, 0, z, BIGGLOW);
                        } else if k < 0.22 {
                            self.p.b.set(x, 0, z, GLOWCAP);
                        } else if k < 0.30 {
                            self.p.b.set(x, 0, z, MUSHROOM);
                        } else if k < 0.42 {
                            self.p.b.set(x, 0, z, FERN);
                        }
                    }
                }
            }
        }
        self.own(17, 0, 14, Thing::Nursery, 0);
        self.stands.insert(Job::Tender as i32, [16, 0, 13, 1]);
    }
    /// Across the water: a seat on steps for the one who remembers, and room for everybody who listens.
    fn council(&mut self) {
        let cx: i32 = 19;
        let cy = LEDGE;
        let cz: i32 = -13;
        for y in -1..=8_i32 {
            for z in -8..=8_i32 {
                for x in -8..=8_i32 {
                    let up = (0_i32).max(y - 2) as f64;
                    let d = ((x * x + z * z) as f64 + up * up * 1.5).sqrt();
                    if d > 7.6 {
                        continue;
                    }
                    let xx = cx + x;
                    let yy = cy + y;
                    let zz = cz + z;
                    if y < 0 {
                        if d < 7.2 {
                            self.p.b.set(xx, yy, zz, if (len(x as f64, z as f64) + 0.5) as i32 % 3 == 0 { CREAM } else { P_PINE });
                            {
                                let mut q = yy - 1;
                                while q > -2 && (self.air(xx, q, zz) || !self.p.b.has(xx, q, zz)) {
                                    let v1 = self.of(xx, q, zz, &WALL);
                                    self.p.b.set(xx, q, zz, v1);
                                    q -= 1;
                                }
                            }
                        }
                        continue;
                    }
                    let wall = d > 6.7;
                    let front = x < -2 && z.abs() < 4 && y < 5;
                    if front || !wall {
                        self.p.b.set(xx, yy, zz, AIR);
                    } else {
                        let v2 = if y == 3 && round(atan2(z as f64, x as f64) * 7.) & 1 == 0 { CREAM } else { self.of(xx, yy, zz, &WALL) };
                        self.p.b.set(xx, yy, zz, v2);
                    }
                }
            }
        }
        for z in -2..=2_i32 {
            for x in 3..=5 {
                self.p.b.set(cx + x, cy, cz + z, if x == 3 { sh(CREAM, S_STAIR) } else { BR_SLATE });
            }
        }
        self.own(cx + 4, cy + 1, cz, Thing::Seat, 0);
        for s in (-1..=1).step_by(2) {
            self.p.b.set(cx + 4, cy + 1, cz + s * 2, LANTERN);
            self.own(cx - 1, cy, cz + s * 3, Thing::Bench, if s > 0 { 2 } else { 3 });
            self.own(cx + 1, cy, cz + s * 4, Thing::Sconce, 0);
        }
        self.p.b.set(cx, cy, cz, at(prop::RUG, 0, 5));
        self.prop(cx + 2, cy, cz - 5, prop::LECTERN, 0);
        self.stands.insert(Job::Echo as i32, [cx + 2, cy, cz, 0]);
        self.p.book0 = Some([cx + 2, cy, cz - 5]);
        self.p.seat0 = Some([cx as f64 + 2.5, cy as f64, cz as f64 + 0.5, -PI / 2.]);
        // from the ring around the well up to the council
        self.steps(9, -9, 0, LEDGE, 1, 0, 1);
    }
    /// Life on every bare piece of rock: mushrooms, crystals, hanging green and stone teeth.
    fn grow(&mut self) {
        for z in -R..=R {
            for x in -R..=R {
                let d = self.out(x as f64, z as f64);
                let q = self.h(x, z, 868);
                if d > 1. {
                    continue;
                }
                let mut top: i32 = -1;
                for y in (8 + 1..=28).rev() {
                    if self.air(x, y, z) {
                        if self.firm(x, y + 1, z) {
                            top = y;
                        }
                        break;
                    }
                }
                if top > 12 && q < 0.055 {
                    let l = 1 + (self.h(x, z, 869) * (if q < 0.012 { 6. } else { 3. })) as i32;
                    {
                        let mut k: i32 = 0;
                        while k < l && self.air(x, top - k, z) {
                            let v1 = if k == l - 1 { STALAC } else { self.of(x, top - k, z, &ROCK) };
                            self.p.b.set(x, top - k, z, v1);
                            k += 1;
                        }
                    }
                } else if top > 10 && q > 0.985 {
                    self.p.b.set(x, top, z, cube(LUMINITE));
                } else if top > 10 && q > 0.965 {
                    self.p.b.set(x, top, z, cube(CRYSTAL_CYAN));
                }
                for y in 1..22 {
                    if !self.air(x, y, z) {
                        continue;
                    }
                    let k = self.p.g.w.n.hash(self.ox + x + y * 57, self.oz + z - y * 23, 870);
                    let side = self.natural(x + 1, y, z) || self.natural(x - 1, y, z) || self.natural(x, y, z + 1) || self.natural(x, y, z - 1);
                    if self.natural(x, y - 1, z) && y > 4 && k < 0.30 {
                        self.p.b.set(x, y, z, if k < 0.10 { BIGGLOW } else if k < 0.20 { GLOWCAP } else { FERN });
                    } else if side && k > 0.975 {
                        let v2 = at(prop::IVY, if self.natural(x + 1, y, z) { 0 } else if self.natural(x - 1, y, z) { 1 } else if self.natural(x, y, z + 1) { 2 } else { 3 }, 0);
                        self.p.b.set(x, y, z, v2);
                    }
                }
            }
        }
        for q in [[0, 0, 11], [-9, 3, 12], [9, 6, 10], [4, -8, 13], [-7, -9, 12], [13, 1, 8], [-3, 12, 10], [18, -12, 14], [-18, 6, 13], [-19, -8, 13], [7, 17, 9]] {
            let mut y: i32 = 30;
            while y > q[2] && !self.air(q[0], y, q[1]) {
                y -= 1;
            }
            if y <= q[2] + 1 {
                continue;
            }
            for k in (q[2] + 1..=y).rev() {
                self.p.b.set(q[0], k, q[1], at(prop::CHAIN, 3, 0));
            }
            self.p.b.set(q[0], q[2], q[1], LANTERN);
        }
        for x in -R..=R {
            for z in -R..=R {
                let f = self.floor(x, z);
                if f != LEDGE && f != 0 || self.out(x as f64, z as f64) > 0.97 || !self.air(x, f, z) || !self.air(x, f + 2, z) {
                    continue;
                }
                let wall = self.natural(x + 1, f + 1, z) || self.natural(x - 1, f + 1, z) || self.natural(x, f + 1, z + 1) || self.natural(x, f + 1, z - 1);
                let k = self.h(x, z, 871);
                if wall && k < 0.11 {
                    self.p.b.set(x, f, z, if k < 0.06 { BIGGLOW } else { GLOWCAP });
                }
            }
        }
        let pots = [[-3, 12], [4, 12], [-4, 4], [5, -4], [6, 9], [-6, 12]];
        for q in &pots {
            if self.air(q[0], 0, q[1]) {
                self.prop(q[0], 0, q[1], if q[0] % 2 == 0 { prop::SHRUB } else { prop::VASES }, 3);
            }
        }
        let lamps = [[-4, 9], [4, 7], [-5, -3], [5, 1], [-3, 16], [3, 16]];
        for q in &lamps {
            if self.air(q[0], 0, q[1]) && self.air(q[0], 2, q[1]) {
                if self.p.f.ready(Thing::Beacon) {
                    self.own(q[0], 0, q[1], Thing::Beacon, 3);
                } else {
                    self.p.b.set(q[0], 0, q[1], BR_SLATE);
                    self.p.b.set(q[0], 1, q[1], sh(BR_SLATE, S_PILLAR));
                    self.p.b.set(q[0], 2, q[1], LANTERN);
                }
            }
        }
    }
    /// Rock that nobody has worked.
    fn natural(&mut self, x: i32, y: i32, z: i32) -> bool {
        let v = self.p.b.get(x, y, z) & 255;
        v == SLATE || v == STONE || v == MOSS
    }
    /// Hangs something on a wall that looks along side, where there is one.
    fn hang(&mut self, d: Thing, x: i32, y: i32, z: i32, side: i32) {
        if self.p.f.ready(d) {
            self.p.b.set(x, y, z, d.voxel(side));
        } else if d.instead() > 0 {
            self.prop(x, y, z, d.instead(), side);
        }
    }
    fn colours(&mut self) {
        for s in (-1..=1).step_by(2) {
            self.hang(if s < 0 { Thing::QuarryFlag } else { Thing::KilnFlag }, s * 6, 7, 19, 2);
        }
        self.hang(Thing::CommonsFlag, 0, DOOR_Y - 3, 21, 2);
        for s in (-1..=1).step_by(2) {
            self.hang(Thing::SpringFlag, s * 4, 5, -21, 3);
        }
        self.hang(Thing::CouncilFlag, 25, LEDGE + 2, -10, 0);
        self.hang(Thing::CommonsPic, 25, LEDGE + 3, -13, 0);
        self.hang(Thing::CouncilFlag, 25, LEDGE + 2, -16, 0);
    }
    fn draw(&mut self) {
        self.hollow();
        self.spring();
        self.workshop();
        self.nursery();
        self.council();
        self.market();
        self.steps(-15, -3, 0, LEDGE, -1, 0, 1);
        self.deck(-20, -19, -4, -2, 99.);
        let _l = [Job::Keeper, Job::Tender, Job::Hewer, Job::Kilner];
        self.stands.insert(Job::Keeper as i32, [8, 0, 15, 0]);
        let well = [-3, 0, -5, 2];
        let stall_a = [-7, 0, 16, 1];
        let bench = self.stands[&(Job::Hewer as i32)];
        let kiln = self.stands[&(Job::Kilner as i32)];
        let bed = self.stands[&(Job::Tender as i32)];
        let beads = [8, 0, 15, 0];
        let seat = self.stands[&(Job::Echo as i32)];
        // the ledge in the west, four round houses that look over the water; a higher one for the oldest
        self.home(-25, LEDGE, -10, 1, 0, 2, &[well, beads], &[Job::Keeper, Job::Merchant]);
        self.home(-26, LEDGE, 2, 1, 0, 4, &[bed, stall_a], &[Job::Tender, Job::Tender]);
        self.home(-23, LEDGE, 13, 1, 0, 7, &[kiln, [7, 0, 24, 1]], &[Job::Kilner, Job::Kilner]);
        self.home(24, LEDGE, -3, -1, 0, 9, &[bench, [-6, 0, 22, 0]], &[Job::Hewer, Job::Hewer]);
        self.home(12, LEDGE, -24, 0, 1, 5, &[seat, [-1, 0, 8, 3]], &[Job::Echo, Job::Bard]);
        // what joins the terraces: a gallery from the council past the masons' door to the road, and a stair to the house over the well
        self.deck(17, 19, -7, 1, 99.);
        self.deck(17, 23, 2, 4, 23.6);
        for z in -4..=4_i32 {
            self.rail(17, z);
        }
        for k in 18..=21 {
            self.rail(k, 5);
        }
        for z in (-4..=4).step_by(4) {
            for y in 0..LEDGE - 1 {
                self.p.b.set(17, y, z, sh(BR_SLATE, S_PILLAR));
            }
        }
        for y in 0..LEDGE - 1 {
            self.p.b.set(21, y, 5, sh(BR_SLATE, S_PILLAR));
        }
        self.deck(13, 13, -10, -8, 99.);
        self.steps(10, -14, 0, LEDGE, 0, -1, 1);
        self.deck(9, 13, -19, -18, 99.);
        for k in 9..=13 {
            for z in -19..=-18_i32 {
                for y in 0..LEDGE - 1 {
                    self.p.b.set(k, y, z, BR_SLATE);
                }
            }
        }
        self.rail(12, -17);
        self.rail(13, -17);
        for z in -19..=-18_i32 {
            self.rail(14, z);
            self.rail(8, z);
        }
        self.way_in();
        self.grow();
        self.colours();
        self.p.chest0 = Some([24, LEDGE, -17]);
        self.p.b.set(24, LEDGE, -17, CHEST);
        for q in [[0, 3], [-2, 10], [3, 10], [-5, 13], [5, 14], [0, -4], [7, -6], [-7, -5], [9, 6], [13, 6], [-8, 9], [-12, 11], [0, 17], [-16, 3]] {
            self.p.spots0.push([q[0] as f64, 0., q[1] as f64, 0.]);
        }
        for q in [[-20, -6], [-20, 7], [20, 1]] {
            self.p.spots0.push([q[0] as f64, LEDGE as f64, q[1] as f64, 0.]);
        }
        self.p.spots0.push([0., DOOR_Y as f64, 25., 0.]);
        self.p.page.clear();
    }
}
