//! Ruins, giant trees and crystal spires in the open land: Gen.ruin, Gen.ancient, Gen.spire.
use super::ids::*;
use super::plan::{Gen, Plan};
use crate::cover::ELDER;
use crate::exact::{atan2, cos, exp, hypot, sin};
use crate::gen_rng::Rng;
use crate::grove::{Put, blob, round};
use crate::land::{SEA, clamp};
use crate::world::Cell;

const FIELDS: i32 = 19;
/// Size of a cell by kind: ruins, trees, spires.
pub const CELL: [i32; 4] = [0, 170, 210, 240];

impl Put for Plan {
    fn put(&mut self, x: i32, y: i32, z: i32, v: u16) {
        self.add(x, y, z, v as i32, 0);
    }
}
impl Rng {
    pub(crate) fn of(seed: i32) -> Rng {
        Rng(seed as u32)
    }
    /// next(n) as Java has it.
    pub(crate) fn n(&mut self, n: i32) -> i32 {
        (self.next() * n as f64) as i32
    }
}
/// Density of rounded ground as a chunk keeps it.
fn dens(d: f64) -> i32 {
    round(clamp(d, -0.99, 1.) * 127.) | 1
}

impl Gen<'_> {
    /// Kind 1 ruin, 2 giant tree, 3 spire.
    pub fn landmark(&mut self, t: i32, (gx, gz): Cell) -> Option<Plan> {
        let w = self.w;
        let size = CELL[t as usize] as f64;
        let r = &mut Rng::of((w.n.hash(gx, gz, 700 + t) * 4e9) as i64 as i32);
        for _ in 0..3 {
            let x = ((gx as f64 + 0.12 + 0.76 * r.next()) * size).floor() as i32;
            let z = ((gz as f64 + 0.12 + 0.76 * r.next()) * size).floor() as i32;
            let (fx, fz) = (x as f64, z as f64);
            let c = *self.column(fx, fz);
            if c.h < SEA + 3. || c.edge < 12. || !w.vacant(self.m, fx, fz) {
                continue;
            }
            if w.chasms_near(self.m, fx, fz, 70.).iter().any(|q| hypot(q[0] - fx, q[1] - fz) < q[2] + 22.) {
                continue;
            }
            let mut rough: f64 = 0.;
            for i in 0..8 {
                let a = i as f64 * 0.7854;
                let h = self.column(fx + cos(a) * 5., fz + sin(a) * 5.).h;
                if h < SEA + 1.5 {
                    rough = 99.;
                }
                rough = rough.max((h - c.h).abs());
            }
            let mut p = Plan::new([x, (c.h - 0.5).floor() as i32, z], "town");
            let s = &w.style;
            match t {
                1 => {
                    if rough > 3.5 || c.mm > 0.5 || r.next() > s.ruins {
                        continue;
                    }
                    self.ruin(&mut p, r, c.wd > 0.4);
                }
                2 => {
                    if rough > 3.5 || c.mm > 0.1 || !(matches!(c.bio, 1 | 3 | 6) || matches!(c.bio, 0 | ELDER | FIELDS) && r.next() < s.giants) {
                        continue;
                    }
                    ancient(&mut p, r, c.bio);
                }
                _ => {
                    if rough > 6. || !(matches!(c.bio, 2 | 7 | 8) || c.mm > 0.2 || r.next() < 0.25 + s.spires) {
                        continue;
                    }
                    spire(&mut p, r);
                }
            }
            return Some(p);
        }
        None
    }

    fn ruin(&mut self, p: &mut Plan, r: &mut Rng, desert: bool) {
        p.clear = 9.;
        let brick = if desert {
            BR_SAND
        } else if r.next() < 0.5 {
            BR_MOSSY
        } else {
            MARBLE
        };
        let [px, py, pz] = p.at;
        let y0 = py + 1;
        match r.n(3) {
            // a broken ring of pillars around a rune
            0 => {
                for i in 0..8 {
                    let a = i as f64 * 6.2832 / 8.;
                    let (x, z) = (px + round(cos(a) * 6.4), pz + round(sin(a) * 6.4));
                    let g = self.ground_y(x as f64 + 0.5, z as f64 + 0.5);
                    let h = 2 + r.n(5);
                    p.add(x, g, z, brick, 0);
                    for y in 1..=h {
                        p.add(x, g + y, z, self.w.facts.sh(brick, S_PILLAR), 0);
                    }
                    if h > 4 {
                        p.add(x, g + h + 1, z, brick, 0);
                    }
                }
                for z in -2i32..=2 {
                    for x in -2i32..=2 {
                        p.add(px + x, y0 - 1, pz + z, if x.abs() + z.abs() < 2 { RUNESTONE } else { brick }, 0);
                        p.add(px + x, y0 - 2, pz + z, brick, 0);
                    }
                }
                p.add(px, y0, pz, CHEST, 0);
                p.add(px, y0, pz + 1, MOONBLOOM, 0);
            }
            // a great arch
            1 => {
                let along = r.next() < 0.5;
                for i in -5i32..=5 {
                    for y in 0..12 {
                        for q in 0..2 {
                            let d = hypot(i as f64, (y - 5).max(0) as f64);
                            if !(3.7..=5.7).contains(&d) || r.next() < 0.1 + if i > 2 && y > 6 { 0.55 } else { 0. } {
                                continue;
                            }
                            let (x, z) = if along { (px + i, pz + q) } else { (px + q, pz + i) };
                            p.add(x, y0 + y - 1, z, if y == 10 || i.abs() == 5 && y == 5 { RUNESTONE } else { brick }, 0);
                        }
                    }
                }
                p.add(px + 1, y0, pz + 1, MOONBLOOM, 0);
            }
            // a ruined tower
            _ => {
                for y in 0..11 {
                    for z in -3i32..=3 {
                        for x in -3i32..=3 {
                            let d = x * x + z * z;
                            if !(7..12).contains(&d) || z == 3 && x == 0 && y < 3 {
                                continue;
                            }
                            let top = 5. + 5. * self.w.n.n2(x as f64 * 0.4 + px as f64, z as f64 * 0.4) + 2.;
                            if (y as f64) < top && r.next() > 0.08 {
                                p.add(px + x, y0 - 1 + y, pz + z, if y == 4 && (x + z & 3) == 0 { RUNESTONE } else { brick }, 0);
                            }
                        }
                    }
                }
                p.add(px, y0, pz, CHEST, 0);
                p.add(px + 1, y0, pz, GLOWCAP, 0);
            }
        }
    }
}

fn ancient(p: &mut Plan, r: &mut Rng, bio: i32) {
    p.clear = 12.;
    let h = 24 + r.n(12);
    let lean = r.next() * 6.28;
    let thick = 2.3 + r.next();
    let [px, base, pz] = p.at;
    let (fx, fz) = (px as f64, pz as f64);
    for y in -4..=h {
        // a smooth trunk with flared roots
        let t = y.max(0) as f64 / h as f64;
        let (cx, cz) = (fx + 0.5 + cos(lean) * t * t * 4., fz + 0.5 + sin(lean) * t * t * 4.);
        for z in -8..=8 {
            for x in -8..=8 {
                let (qx, qz) = ((px + x) as f64 + 0.5 - cx, (pz + z) as f64 + 0.5 - cz);
                let a = atan2(qz, qx);
                let wide = thick * (1. - t * 0.5) + exp(-(y + 1).max(0) as f64 * 0.42) * (2.4 + 1.9 * cos(a * 5. + lean));
                let d = wide - hypot(qx, qz);
                if d > -1. {
                    p.add(px + x, base + y, pz + z, ANCIENTWOOD, dens(d));
                }
            }
        }
    }
    let (ex, ez) = (px + round(cos(lean) * 4.), pz + round(sin(lean) * 4.));
    let leaf = if bio == 3 { L_CHERRY } else { L_ANCIENT } as u16;
    blob(p, r, ex as f64, (base + h + 2) as f64, ez as f64, 7.2, 3.4, leaf);
    let mut a = r.next() * 6.;
    for _ in 0..6 {
        let by = base + h - 9 + r.n(7);
        let len = 6 + r.n(3);
        let t = (by - base) as f64 / h as f64;
        let (ox, oz) = (fx + cos(lean) * t * t * 4., fz + sin(lean) * t * t * 4.);
        let [mut x, mut y, mut z] = [px, by, pz];
        for k in 1..=len {
            (x, y, z) = (round(ox + cos(a) * k as f64), by + k * 2 / 3, round(oz + sin(a) * k as f64));
            if k > 1 {
                p.add(x, y, z, T_JUNGLE, 0);
            }
        }
        blob(p, r, x as f64, (y + 1) as f64, z as f64, 4.4, 2.2, leaf);
        for _ in 0..2 {
            let gx = x + r.n(5) - 2;
            p.add(gx, y - 2, z + r.n(5) - 2, GLOWFRUIT, 0);
        }
        a += 6.283 / 6.;
    }
}

fn spire(p: &mut Plan, r: &mut Rng) {
    p.clear = 8.;
    let id = if r.next() < 0.5 { CRYSTAL_CYAN } else { CRYSTAL_PINK };
    let [px, py, pz] = p.at;
    for i in 0..5 + r.n(4) {
        let first = i == 0;
        let a = if first { 0. } else { r.next() * 6.283 };
        let tilt = if first { 0.1 } else { 0.3 + r.next() * 0.45 };
        let len = if first { 13. + r.next() * 8. } else { 4. + r.next() * 6. };
        let rad = if first { 2. + r.next() * 0.7 } else { 0.9 + r.next() * 0.7 };
        let (dx, dy, dz) = (cos(a) * sin(tilt), cos(tilt), sin(a) * sin(tilt));
        let off = if first { 0. } else { 2.4 };
        let (ox, oy, oz) = (px as f64 + 0.5 + cos(a) * off, (py - 1) as f64, pz as f64 + 0.5 + sin(a) * off);
        let e = (len * sin(tilt) + rad + 2.).ceil() as i32;
        let mut y = -2;
        while y as f64 <= len + 2. {
            for z in -e..=e {
                for x in -e..=e {
                    let q = [(px + x) as f64 + 0.5 - ox, (py + y) as f64 + 0.5 - oy, (pz + z) as f64 + 0.5 - oz];
                    let t = q[0] * dx + q[1] * dy + q[2] * dz;
                    let (qx, qy, qz) = (q[0] - dx * t, q[1] - dy * t, q[2] - dz * t);
                    let turn = atan2(qz, qx);
                    let far = (qx * qx + qy * qy + qz * qz).sqrt();
                    let hex = cos(((turn % 1.0472) + 1.0472) % 1.0472 - 0.5236);
                    let d = (rad * ((len - t) / (len * 0.38)).min(1.) - far * hex).min(t + 3.) * 0.9;
                    if d > -1. {
                        p.add(px + x, py + y, pz + z, id, dens(d));
                    }
                }
            }
            y += 1;
        }
    }
}
