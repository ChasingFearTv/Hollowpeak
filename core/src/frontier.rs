//! Roads between the towns and landmarks beside them: Frontier.java. Works on natural soil before anything is built on it.
use crate::blocks::*;
use crate::chunk::{Chunk, W};
use crate::exact::{cos, hypot, sin};
use crate::java_random::Random;
use crate::land::{SEA, hollow};
use crate::rules::Rules;
use crate::world::{Col, Walker, World};
use std::f64::consts::PI;

/// Distance between towns.
const STEP: i32 = 570;

/// One road from town to town, or into the open.
struct Road {
    x: i32,
    z: i32,
    dx: f64,
    dz: f64,
    len: f64,
    seed: i32,
}

impl Road {
    fn bend(&self, t: f64) -> f64 {
        let s = self.seed as f64;
        (16. * sin(t * 0.026 + s) + 5. * sin(t * 0.069 + s)) * sin(t * PI / self.len)
    }
}

impl World {
    fn planned(&self, x: i32, z: i32, bio: i32) -> bool {
        let roll = self.n.hash(x, z, 7123);
        if self.style.wilds && bio == 24 {
            // crystal ribs follow the rims of the pools
            let k = hollow(&self.n, x as f64, z as f64);
            return k > 0.04 && k < 0.26 && roll < 0.5;
        }
        bio >= 20
            && roll
                < match bio {
                    20 => 0.67,
                    23 => 0.20,
                    27 => 0.10,
                    _ => 0.24,
                }
    }

    /// Same places and roads as dress, including those of neighbouring chunks.
    pub fn frontier_reserved(&self, m: &mut Walker, x: i32, z: i32, radius: i32) -> bool {
        let reach = radius + 5;
        let span = |v: i32| (v - reach - 8 + 15) >> 4..=(v + reach - 8) >> 4;
        let mut o = Col::DRY;
        for i in span(x) {
            for j in span(z) {
                let (a, b) = (i * 16 + 8, j * 16 + 8);
                if self.n.hash(a, b, 7123) < 0.67 {
                    self.land(m, a as f64 + 0.5, b as f64 + 0.5, &mut o);
                    if self.planned(a, b, o.bio) {
                        return true;
                    }
                }
            }
        }
        self.roads(m, x, z, |r| {
            if r.len < 1. {
                return false;
            }
            let (u, v) = ((x - r.x) as f64, (z - r.z) as f64);
            let t = (u * r.dx + v * r.dz) / r.len;
            let radius = radius as f64;
            t >= -radius && t <= r.len + radius && ((u * r.dz - v * r.dx) / r.len - r.bend(t)).abs() < 2. + 1.85 * radius
        })
    }

    /// Shows every road around a place until one says yes.
    fn roads(&self, m: &mut Walker, x: i32, z: i32, mut hit: impl FnMut(&Road) -> bool) -> bool {
        // realm/trail.rs knows better ways
        if self.style.realms {
            return false;
        }
        let (a, b, wilds) = (x.div_euclid(STEP), z.div_euclid(STEP), self.style.wilds);
        let back = if wilds { 2 } else { 1 };
        for i in a - back..=a + 1 {
            for j in b - back..=b + 1 {
                let Some(from) = self.site(m, (i, j)) else { continue };
                for d in 0..3 {
                    let to = if d == 2 {
                        let angle = from.seed as f64 * 0.013;
                        Some((from.x + (sin(angle) * 245.) as i32, from.z + (cos(angle) * 245.) as i32))
                    } else {
                        let mut next = |far: i32| self.site(m, if d == 0 { (i + far, j) } else { (i, j + far) });
                        // past a cell without a town
                        next(1).or_else(|| if wilds { next(2) } else { None }).map(|s| (s.x, s.z))
                    };
                    let Some((x, z)) = to else { continue };
                    let (dx, dz) = ((x - from.x) as f64, (z - from.z) as f64);
                    if hit(&Road { x: from.x, z: from.z, dx, dz, len: hypot(dx, dz), seed: from.seed.wrapping_add(d) }) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn frontier(&self, m: &mut Walker, t: &Rules, c: &mut Chunk) {
        let (x0, z0) = (c.cx * 32, c.cz * 32);
        self.roads(m, x0, z0, |r| {
            trail(c, r);
            false
        });
        let ecology = self.style.ecology;
        let r = &mut Random::new((c.cx as i64 * 71316553) ^ (c.cz as i64 * 9721769) ^ self.style.seed as i64);
        for i in 0..4 {
            let (mut x, mut z) = (6 + 16 * (i % 2) + r.index(4), 6 + 16 * (i / 2) + r.index(4));
            let mut bio = c.bio[(x + 32 * z) as usize] as i32;
            if ecology {
                (x, z) = (8 + 16 * (i % 2), 8 + 16 * (i / 2));
                bio = c.bio[(x + 32 * z) as usize] as i32;
                if !self.planned(x0 + x, z0 + z, bio) || !self.clear(m, (x0 + x) as f64, (z0 + z) as f64, 7.) {
                    continue;
                }
            } else if bio < 20
                || r.next()
                    > match bio {
                        20 => 0.88,
                        23 => 0.26,
                        _ => 0.42,
                    }
            {
                continue;
            }
            let y = floor(c, x, z);
            if y < 0 {
                continue;
            }
            let mut free = true;
            for u in -5..=5 {
                for v in -5..=5 {
                    let h = floor(c, x + u, z + v);
                    free &= h >= 0 && (h - y).abs() <= 3 && c.t[at(x + u, h, z + v)] != PATH;
                }
            }
            if free {
                landmark(t, c, [x, y, z], bio, r, ecology);
            }
        }
    }
}

fn at(x: i32, y: i32, z: i32) -> usize {
    y as usize + H * (x as usize + CS * z as usize)
}

/// Natural soil to build on, or -1.
fn floor(c: &Chunk, x: i32, z: i32) -> i32 {
    let o = &c.cols[x as usize + 1 + (z as usize + 1) * W];
    if o.h < SEA + 1. || o.h > (H - 22) as f64 || o.edge < 2. || o.mm > 0.38 {
        return -1;
    }
    let mut y = o.h as i32 + 6;
    while y as f64 >= o.h - 5. {
        let i = at(x, y, z);
        if c.t[i] == AIR {
            y -= 1;
            continue;
        }
        let good = matches!(c.t[i] & 255, GRASS | MOSS | DIRT | SAND | REDROCK | SNOW | STONE | PATH) || o.habitat >= 0 && matches!(c.t[i] & 255, SLATE | CLAY);
        return if c.t[i + 1] == AIR && good { y } else { -1 };
    }
    -1
}

fn trail(c: &mut Chunk, r: &Road) {
    if r.len < 1. {
        return;
    }
    let (ux, uz) = (r.dx / r.len, r.dz / r.len);
    let (x0, z0) = (c.cx * 32, c.cz * 32);
    if ((x0 + 16 - r.x) as f64 * uz - (z0 + 16 - r.z) as f64 * ux).abs() > 49. {
        return;
    }
    for x in 0..32 {
        for z in 0..32 {
            let (u, v) = ((x0 + x - r.x) as f64, (z0 + z - r.z) as f64);
            let t = u * ux + v * uz;
            if t < 0. || t > r.len || (u * uz - v * ux - r.bend(t)).abs() > 1.5 + 0.35 * sin(t * 0.12) {
                continue;
            }
            let h = floor(c, x, z);
            if h > 0 {
                c.t[at(x, h, z)] = PATH;
            }
        }
    }
}

fn landmark(rules: &Rules, c: &mut Chunk, [x, ground, z]: [i32; 3], bio: i32, r: &mut Random, ecology: bool) {
    let height = 5 + r.index(5);
    let turn = r.index(4);
    for u in -5..=5i32 {
        for v in -5..=5i32 {
            let (dx, dz) = match turn {
                0 => (u, v),
                1 => (v, -u),
                2 => (-u, -v),
                _ => (-v, u),
            };
            let (x, z) = (x + dx, z + dz);
            let y = floor(c, x, z);
            let (a, b) = (u.abs(), v.abs());
            let d = a.max(b);
            let (mut h, mut mat, mut cap) = (0, BR_STONE, 0);
            match bio {
                20 => {
                    // broken cloisters
                    if a == 4 && (b == 4 || b == 0) {
                        h = 2 + r.index(height);
                        cap = MARBLE;
                    } else if d == 4 && (v > 0 || a > 1) {
                        h = r.index(4);
                    } else if r.index(10) == 0 {
                        h = 1;
                    }
                    mat = if r.yes() { BR_MOSSY } else { COBBLE };
                }
                21 => {
                    if d == 0 {
                        h = height;
                        cap = RUNESTONE;
                    } else if a == 3 && b % 3 == 0 {
                        h = 2;
                    }
                    mat = BR_SLATE;
                }
                22 => {
                    if a == 3 && b == 3 || d == 0 {
                        h = if d == 0 { 3 } else { height };
                        cap = CRYSTAL_PINK;
                    } else if d == 3 && a + b > 3 {
                        h = 1;
                    }
                    mat = MARBLE;
                }
                23 => {
                    if d == 3 && !(v == -3 && a < 2) {
                        h = height + i32::from((a + b) % 2 == 0);
                    }
                    mat = if b == 3 && a == 3 { LOG_OAK } else { BR_STONE };
                }
                24 => {
                    if d <= 2 && r.index(3) == 0 {
                        h = 1 + r.index(height - 2 * d + 1);
                        cap = CRYSTAL_CYAN;
                    }
                    mat = BR_SLATE;
                }
                25 => {
                    if d == 0 || d == 3 && r.yes() {
                        h = 1 + r.index(if d == 0 { height } else { 3 });
                    }
                    mat = BR_CLAY;
                }
                26 => {
                    if b == 0 && a == 2 {
                        h = height;
                        cap = CRYSTAL_CYAN;
                    } else if b == 0 && a < 2 {
                        h = 1;
                    }
                    mat = MARBLE;
                }
                27 => {
                    if d == 2 && (a + b) % 2 == 0 {
                        h = 2 + r.index(4);
                        cap = L_ELDER;
                    }
                    mat = LOG_OAK;
                }
                28 => {
                    if b == 0 && a == 4 {
                        h = height;
                    } else if b == 0 && a == 3 {
                        h = 2;
                    }
                    mat = MARBLE;
                }
                29 => {
                    if b <= 2 && a <= 3 {
                        h = 4 - a;
                        cap = ICE;
                    }
                    mat = BR_SLATE;
                }
                30 => {
                    if a == 3 && b == 2 {
                        h = 5;
                    } else if v == 1 && a <= 3 {
                        h = 1;
                    }
                    mat = LOG_PALM;
                }
                _ => {}
            }
            let base = at(x, 0, z);
            let top = (y + 1).max(ground + h);
            if h > 0 {
                let low = ground.min(y);
                for k in low..=top {
                    let i = (base as i32 + k) as usize;
                    c.t[i] = mat;
                    c.d[i] = 127;
                }
            }
            if cap != 0 {
                let i = base + top as usize + 1;
                c.t[i] = cap;
                // Frostveil's caps are natural ice: smooth ground needs the matching density
                if ecology && rules.kind[(cap & 255) as usize] == K_SMOOTH {
                    c.d[i] = 127;
                }
            }
            if bio == 28 && b == 0 && a < 4 {
                c.t[base + (ground + height) as usize] = MARBLE;
            }
            if bio == 30 && a <= 3 && b <= 2 {
                c.t[base + ground as usize + 5] = if a % 2 == 0 { ROOF_RED } else { THATCH };
            }
        }
    }
}
