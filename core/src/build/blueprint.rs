//! A building before it stands somewhere: Blueprint.java. The origin is the ground in front of the door, the building extends towards -z.
use super::facts::{Facts, sh};
use super::ids::*;
use std::collections::HashMap;

#[derive(Clone, Default)]
pub struct Blueprint {
    /// x, y, z, voxel; AIR clears.
    pub cells: Vec<[i32; 4]>,
    /// Where each place is in the list, as far as somebody has asked.
    index: HashMap<i32, usize>,
    mapped: usize,
}

fn key(x: i32, y: i32, z: i32) -> i32 {
    (x + 128) | (y + 128) << 8 | (z + 128) << 16
}

impl Blueprint {
    fn find(&mut self, x: i32, y: i32, z: i32) -> Option<usize> {
        for (i, c) in self.cells.iter().enumerate().skip(self.mapped) {
            self.index.insert(key(c[0], c[1], c[2]), i);
        }
        self.mapped = self.cells.len();
        self.index.get(&key(x, y, z)).copied()
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, v: i32) {
        match self.find(x, y, z) {
            Some(i) => self.cells[i][3] = v,
            None => self.cells.push([x, y, z, v]),
        }
    }
    pub fn has(&mut self, x: i32, y: i32, z: i32) -> bool {
        self.find(x, y, z).is_some()
    }
    /// 0 where there is nothing.
    pub fn get(&mut self, x: i32, y: i32, z: i32) -> i32 {
        self.find(x, y, z).map_or(0, |i| self.cells[i][3])
    }
    pub fn fill(&mut self, a: [i32; 3], b: [i32; 3], v: i32) {
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                for x in a[0]..=b[0] {
                    self.set(x, y, z, v);
                }
            }
        }
    }
    pub fn rotated(&self, f: &Facts, turns: i32) -> Blueprint {
        let cells = self.cells.iter().map(|&[x, y, z, v]| {
            let (x, z) = spin(x, z, turns & 3);
            [x, y, z, f.turned(v, turns)]
        });
        Blueprint { cells: cells.collect(), ..Blueprint::default() }
    }

    /// A roof that rises from all four sides. swept lets the corners of the eaves turn up, as in the east.
    pub fn hip(&mut self, f: &Facts, [x0, x1, z0, z1]: [i32; 4], y: i32, roof: i32, swept: bool) {
        let (mut a0, mut a1, mut c0, mut c1, mut k) = (x0 - 1, x1 + 1, z0 - 1, z1 + 1, 0);
        let of = |s| f.sh(roof, s);
        while a0 <= a1 && c0 <= c1 {
            let yy = y + k;
            if a0 == a1 || c0 == c1 {
                self.fill([a0, yy, c0], [a1, yy, c1], of(S_SLAB));
                break;
            }
            for x in a0 + 1..a1 {
                self.set(x, yy, c0, of(S_SLOPE + 2));
                self.set(x, yy, c1, of(S_SLOPE + 3));
            }
            for z in c0 + 1..c1 {
                self.set(a0, yy, z, of(S_SLOPE));
                self.set(a1, yy, z, of(S_SLOPE + 1));
            }
            for (q, (x, z)) in [(a0, c0), (a1, c0), (a1, c1), (a0, c1)].into_iter().enumerate() {
                self.set(x, yy, z, of(S_CORNER + q as i32));
            }
            if swept && k == 0 {
                for (x, z) in [(a0 - 1, c0 - 1), (a1 + 1, c0 - 1), (a1 + 1, c1 + 1), (a0 - 1, c1 + 1)] {
                    self.set(x, yy, z, of(S_SLAB));
                }
            }
            if k > 0 {
                for z in c0 + 1..c1 {
                    for x in a0 + 1..a1 {
                        if self.get(x, yy, z) == 0 {
                            self.set(x, yy, z, AIR);
                        }
                    }
                }
            }
            (a0, a1, c0, c1, k) = (a0 + 1, a1 - 1, c0 + 1, c1 - 1, k + 1);
        }
    }
    /// A roof whose ridge runs along x; the span along z must be odd.
    pub fn gable(&mut self, f: &Facts, [x0, x1, z0, z1]: [i32; 4], y: i32, roof: i32, wall: i32) {
        let half = (z1 - z0) / 2;
        for k in -1..=half {
            let yy = y + k;
            for x in x0 - 1..=x1 + 1 {
                if k == half {
                    self.set(x, yy, z0 + half, f.sh(roof, S_SLAB));
                    if yy > y {
                        let v = if k > 0 && (x < x0 || x > x1) { AIR } else { self.get(x, yy - 1, z0 + half) };
                        self.set(x, yy - 1, z0 + half, v);
                    }
                } else {
                    self.set(x, yy, z0 + k, f.sh(roof, S_SLOPE + 2));
                    self.set(x, yy, z1 - k, f.sh(roof, S_SLOPE + 3));
                }
            }
            if k >= 0 {
                for z in z0 + k + 1..=z1 - k - 1 {
                    self.set(x0, yy, z, wall);
                    self.set(x1, yy, z, wall);
                    for x in x0 + 1..x1 {
                        self.set(x, yy, z, AIR);
                    }
                }
            }
        }
    }
    /// Four walls with posts at the corners; base is the lowest row, 0 for none of its own.
    pub fn walls(&mut self, [x0, x1, z0, z1]: [i32; 4], y0: i32, y1: i32, post: i32, base: i32, wall: i32) {
        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let (ex, ez) = (x == x0 || x == x1, z == z0 || z == z1);
                    let v = match (ex, ez) {
                        (true, true) => post,
                        (false, false) => AIR,
                        _ if y == y0 && base != 0 => base,
                        _ => wall,
                    };
                    self.set(x, y, z, v);
                }
            }
        }
    }
    pub fn door(&mut self, x: i32, y: i32, z: i32, side: i32) {
        self.set(x, y, z, DOOR | side << 8);
        self.set(x, y + 1, z, DOOR | (side | 8) << 8);
    }
    pub fn tower() -> Blueprint {
        let mut b = Blueprint::default();
        let rr: i32 = 3;
        let cz = -4;
        for y in -1..=13 {
            for z in -rr..=rr {
                for x in -rr..=rr {
                    let d = x * x + z * z;
                    let inside = d < 12;
                    let wall = inside && (x.abs() == rr || z.abs() == rr || d >= 8);
                    if !inside {
                        continue;
                    }
                    let v = if y == -1 || y == 6 || y == 11 { if wall { BR_STONE } else { P_OAK } } else if y > 11 { if wall && y == 12 { if x + z & 1 == 0 { BR_STONE } else { sh(BR_STONE, S_SLAB) } } else { AIR } } else if wall { BR_STONE } else { AIR };
                    b.set(x, y, cz + z, v);
                }
            }
        }
        for y in 0..=11 {
            b.set(0, y, cz - 2, LADDER | 2 << 8);
        }
        b.door(0, 0, cz + rr, 3);
        b.fill([-1, 0, 0], [1, 2, 1], AIR);
        for y in [3, 8] {
            b.set(rr, y, cz, sh(GLASS, S_PANEL_Z));
            b.set(-rr, y, cz, sh(GLASS, S_PANEL_Z));
            b.set(0, y, cz + rr, sh(GLASS, S_PANEL_X));
        }
        b.set(2, 0, cz, LANTERN);
        b.set(2, 7, cz, LANTERN);
        for x in [-2, 2] {
            for z in [-2, 2] {
                b.set(x, 12, cz + z, sh(LOG_OAK, S_PILLAR));
                b.set(x, 13, cz + z, sh(LOG_OAK, S_PILLAR));
                b.set(x, 14, cz + z, LANTERN);
            }
        }
        b
    }
    pub fn well(f: &Facts) -> Blueprint {
        let mut b = Blueprint::default();
        b.fill([-1, -2, -2], [1, 0, 0], BR_STONE);
        b.set(0, 0, -1, AIR);
        b.set(0, -1, -1, WATER);
        b.set(0, -2, -1, WATER);
        for x in [-1, 1] {
            b.set(x, 1, -1, f.sh(LOG_OAK, S_FENCE));
            b.set(x, 2, -1, f.sh(LOG_OAK, S_FENCE));
        }
        for x in -2..=2 {
            b.set(x, 3, -2, f.sh(ROOF_RED, S_SLOPE + 2));
            b.set(x, 3, 0, f.sh(ROOF_RED, S_SLOPE + 3));
            b.set(x, 3, -1, ROOF_RED);
        }
        b
    }
}

/// Quarter turns of a place.
pub fn spin(mut x: i32, mut z: i32, turns: i32) -> (i32, i32) {
    for _ in 0..turns {
        (x, z) = (-z, x);
    }
    (x, z)
}
