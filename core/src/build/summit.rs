//! What waits on the highest mountains: Summit.java. A dragon's hoard, a star forge or a hermitage.
use super::blueprint::Blueprint;
use super::facts::at;
use super::ids::*;
use super::plan::{About, Gen, NONE, Plan, Vol};
use crate::exact::{atan2, cos, hypot, sin};
use crate::gen_rng::Rng;
use crate::grove::round;
use crate::noise::ss;
use crate::terrain::over;
use crate::world::Cell;

pub const CELL: i32 = 1400;
/// A mountain has to be this high.
const HIGH: f64 = 385.;
/// How many names there are for mountains, and for people.
const TOWNS: i32 = 44;
const PEOPLE: i32 = 60;

#[derive(Clone, Copy, PartialEq)]
pub enum Type {
    Lair,
    Forge,
    Sage,
}
pub struct Site {
    at: [i32; 3],
    seed: i32,
    kind: Type,
    /// Number of its name.
    name: i32,
}
/// What the game wants to know about a summit; the rest is in the plan.
pub struct Summit {
    pub site: Site,
    pub chest: Option<[i32; 3]>,
    pub altar: Option<[i32; 3]>,
    pub book: Option<[i32; 3]>,
    pub bed: Option<[f64; 3]>,
    /// Where watchers stand, and the way they look.
    pub posts: Vec<[f64; 4]>,
    /// Who wrote the page.
    pub who: i32,
}
impl Summit {
    pub fn numbers(&self, out: &mut Vec<f64>) {
        let s = &self.site;
        out.extend([s.at[0], s.at[1], s.at[2], s.seed, s.kind as i32, s.name, self.who].map(f64::from));
        for p in [self.chest, self.altar, self.book] {
            out.push(f64::from(p.is_some()));
            out.extend(p.unwrap_or_default().map(f64::from));
        }
        out.push(f64::from(self.bed.is_some()));
        out.extend(self.bed.unwrap_or_default());
        out.push(self.posts.len() as f64);
        out.extend(self.posts.as_flattened());
    }
}

/// Math.IEEEremainder for small quotients.
pub fn remainder(x: f64, y: f64) -> f64 {
    let mut n = (x / y).round_ties_even();
    let mut r = (-n).mul_add(y, x);
    if r.abs() * 2. > y {
        n += r.signum();
        r = (-n).mul_add(y, x);
    }
    r
}

impl Gen<'_> {
    pub fn summit(&mut self, k: Cell) -> Option<Plan> {
        let site = self.find_summit(k)?;
        let mut p = Plan::new(site.at, "town");
        let r0 = if site.kind == Type::Lair { 13 } else { 12 };
        let r = r0 + 11;
        let [x, y, z] = site.at;
        let top = y + 1;
        p.clear = (r0 + 4) as f64;
        p.grow(x - r, z - r);
        p.grow(x + r, z + r);
        let mut b = Peak {
            vol: Vol::new([x - r, top - 22, z - r], [x + r, top + 26, z + r]),
            r: Rng::of(site.seed.wrapping_mul(17).wrapping_add(3)),
            r0,
            x,
            z,
            top,
            hill: Hill { t: Vec::new(), w: 0, x0: 0, z0: 0, top: top as f64 },
            s: Summit { site, chest: None, altar: None, book: None, bed: None, posts: Vec::new(), who: 0 },
            g: self,
        };
        b.shape(r);
        match b.s.site.kind {
            Type::Lair => b.lair(),
            Type::Forge => b.forge(),
            Type::Sage => b.sage(),
        }
        (p.vol, p.about) = (Some(b.vol), About::Summit(b.s));
        Some(p)
    }

    /// The highest place of a grid cell if it is high enough.
    fn find_summit(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        let n = 25;
        let st = CELL / n;
        let mut best: Vec<[f64; 3]> = Vec::new();
        for j in 0..n {
            for i in 0..n {
                let (x, z) = ((gx * CELL) as f64 + (i as f64 + 0.5) * st as f64, (gz * CELL) as f64 + (j as f64 + 0.5) * st as f64);
                w.land(self.m, x, z, &mut self.c);
                let mut q = [x, z, self.c.h];
                if q[2] < HIGH - 170. {
                    continue;
                }
                if let Some(b) = best.iter_mut().find(|b| hypot(b[0] - x, b[1] - z) < 130.) {
                    if q[2] > b[2] {
                        *b = q;
                    }
                    continue;
                }
                for b in &mut best {
                    if b[2] < q[2] {
                        std::mem::swap(b, &mut q);
                    }
                }
                if best.len() < 6 {
                    best.push(q);
                }
            }
        }
        let mut top: Option<[f64; 3]> = None;
        for mut p in best {
            let mut h = self.column(p[0], p[1]).h;
            let mut s = 24.;
            while s >= 1. {
                let was = h;
                h = self.uphill(&mut p, s, h);
                if was > h - 1e-9 {
                    s /= 2.;
                }
            }
            let cell = |v: f64| (v.floor() as i32).div_euclid(CELL);
            if cell(p[0]) != gx || cell(p[1]) != gz || h < HIGH || top.is_some_and(|t| t[2] >= h) {
                continue;
            }
            top = Some([p[0], p[1], h]);
        }
        let top = top?;
        let (x, z) = (top[0].floor() as i32, top[1].floor() as i32);
        let (fx, fz) = (x as f64, z as f64);
        if self.column(fx, fz).edge < 26. || w.chasms_near(self.m, fx, fz, 60.).iter().any(|q| hypot(q[0] - fx, q[1] - fz) < q[2] + 40.) {
            return None;
        }
        let seed = (w.n.hash(gx, gz, 760) * 4e9) as i64 as i32;
        let mut r = Rng::of(seed);
        let k = r.next();
        let kind = if k < 0.46 {
            Type::Lair
        } else if k < 0.74 {
            Type::Forge
        } else {
            Type::Sage
        };
        let name = r.n(TOWNS);
        let (mut sum, mut m) = (0., 0);
        for j in (-10..=10).step_by(2) {
            for i in (-10..=10).step_by(2) {
                if i * i + j * j <= 100 {
                    sum += self.column((x + i) as f64 + 0.5, (z + j) as f64 + 0.5).h;
                    m += 1;
                }
            }
        }
        Some(Site { at: [x, (sum / m as f64).floor() as i32 - 1, z], seed, kind, name })
    }
    fn uphill(&mut self, p: &mut [f64; 3], s: f64, h: f64) -> f64 {
        let (mut b, mut to) = (h, [p[0], p[1]]);
        for i in 0..8 {
            let a = i as f64 * 0.7854;
            let (x, z) = (p[0] + cos(a) * s, p[1] + sin(a) * s);
            let v = self.column(x, z).h;
            if v > b + 1e-6 {
                b = v;
                to = [x, z];
            }
        }
        (p[0], p[1]) = (to[0], to[1]);
        b
    }
}

/// The shape the top is given.
struct Hill {
    t: Vec<f64>,
    w: i32,
    x0: i32,
    z0: i32,
    top: f64,
}
impl Hill {
    fn at(&self, x: i32, z: i32) -> f64 {
        let (i, j) = (x - self.x0, z - self.z0);
        if i < 0 || j < 0 || i >= self.w || j >= self.w { self.top } else { self.t[(i + j * self.w) as usize] }
    }
    fn floor(&self, x: i32, z: i32) -> i32 {
        (self.at(x, z) + 0.5).floor() as i32
    }
}

struct Peak<'a, 'b> {
    g: &'a mut Gen<'b>,
    vol: Vol,
    r: Rng,
    /// Radius of the level place.
    r0: i32,
    x: i32,
    z: i32,
    top: i32,
    hill: Hill,
    s: Summit,
}

impl Peak<'_, '_> {
    /// Levels the top and lets it run out into the mountain, whose own roughness comes back towards the edge.
    fn shape(&mut self, r: i32) {
        let w = r * 2 + 3;
        let (x0, z0) = (self.x - r - 1, self.z - r - 1);
        let world = self.g.w;
        let n = &world.n;
        let kind = self.s.site.kind;
        let (top, r0) = (self.top as f64, self.r0 as f64);
        let cells = (w * w) as usize;
        let (mut t, mut nat, mut amp) = (vec![0.; cells], vec![0.; cells], vec![0.; cells]);
        for j in 0..w {
            for i in 0..w {
                let (x, z) = ((x0 + i) as f64 + 0.5, (z0 + j) as f64 + 0.5);
                let d = hypot(x - self.x as f64 - 0.5, z - self.z as f64 - 0.5);
                let c = self.g.column(x, z);
                let (h, mm) = (c.h, c.mm);
                let k = ss(r0 - 1., r0 + 9.5, d + 1.4 * n.n2(x * 0.1, z * 0.1));
                let q = (i + j * w) as usize;
                nat[q] = h;
                amp[q] = mm * 5.5 * k;
                let mut v = top + 0.25 * n.n2(x * 0.15, z * 0.15) + (h - top) * k;
                if kind == Type::Lair && d < 7. {
                    let q = 1. - d / 6.4;
                    if q > 0. {
                        v += (q * 3.4).min(1.9) + 0.16 * n.n2(x * 0.5, z * 0.5);
                    }
                }
                t[q] = v;
            }
        }
        for j in 1..w - 1 {
            for i in 1..w - 1 {
                let k = (i + j * w) as usize;
                let (x, z) = (x0 + i, z0 + j);
                let (sx, sz) = ((t[k + 1] - t[k - 1]) * 0.5, (t[k + w as usize] - t[k - w as usize]) * 0.5);
                let s2 = sx * sx + sz * sz;
                let inv = 1. / (1. + s2.min(36.)).sqrt();
                let h = t[k];
                let d = hypot((x - self.x) as f64, (z - self.z) as f64);
                if d > r0 + 10.4 {
                    continue;
                }
                let a = amp[k] + (s2.sqrt() - 0.7).max(0.).min(1.2) * 4. * ss(r0, r0 + 9.5, d);
                let (fx, fz) = (x as f64, z as f64);
                let c = *self.g.column(fx + 0.5, fz + 0.5);
                let lo = (nat[k] - 7.).min(h - 6.).max(self.vol.y0 as f64) as i32;
                let hi = (nat[k] + 7.).max(h + 4.).min((self.vol.y0 + self.vol.h - 1) as f64) as i32;
                let mut depth = 0;
                for y in (lo..=hi).rev() {
                    let fy = y as f64 + 0.5;
                    let v = (h - y as f64 - 0.5 + a * over(n, fx + 0.5, fy, fz + 0.5)) * inv;
                    if v <= 0. {
                        self.vol.rock(x, y, z, AIR, v);
                        depth = 0;
                        continue;
                    }
                    let mut id = STONE;
                    if kind == Type::Lair && d < 6.2 && y >= self.top - 1 {
                        id = HOARD;
                    } else if depth < 3 {
                        let cov = world.cover(&c, inv, fy, fx, fz) as i32;
                        let m = n.n2(fx * 0.17 + 40., fz * 0.17);
                        id = if d < r0 + 1.5 {
                            match kind {
                                Type::Lair if m > 0.15 => SLATE,
                                Type::Lair if m < -0.25 => DIRT,
                                Type::Sage => if depth == 0 { GRASS } else { DIRT },
                                Type::Forge if m > 0.2 => SLATE,
                                _ => STONE,
                            }
                        } else if depth < if cov == SNOW { 2 } else { 1 } {
                            cov
                        } else {
                            STONE
                        };
                    }
                    self.vol.rock(x, y, z, id, v);
                    depth += 1;
                }
            }
        }
        self.hill = Hill { t, w, x0, z0, top };
    }

    fn set(&mut self, x: i32, y: i32, z: i32, v: i32) {
        self.vol.set(&self.g.w.facts, self.x + x, y, self.z + z, v);
    }
    /// Something that stands on the natural ground.
    fn put(&mut self, x: i32, z: i32, v: i32) -> [i32; 3] {
        let y = self.hill.floor(self.x + x, self.z + z);
        self.set(x, y, z, v);
        [self.x + x, y, self.z + z]
    }
    fn sh(&self, id: i32, shape: i32) -> i32 {
        self.g.w.facts.sh(id, shape)
    }
    /// A tapering rod of round stone, d long, that starts at p.
    fn rod(&mut self, p: [f64; 3], mut d: [f64; 3], len: f64, r0: f64, r1: f64, id: i32) {
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        d = d.map(|v| v / l);
        let e = r0.max(r1) + 1.3;
        let lo = |k: usize| (p[k].min(p[k] + d[k] * len) - e).floor() as i32;
        let hi = |k: usize| (p[k].max(p[k] + d[k] * len) + e).ceil() as i32;
        for k in lo(2)..=hi(2) {
            for i in lo(0)..=hi(0) {
                for j in lo(1)..=hi(1) {
                    let (px, py, pz) = (i as f64 + 0.5 - p[0], j as f64 + 0.5 - p[1], k as f64 + 0.5 - p[2]);
                    let t = len.min(px * d[0] + py * d[1] + pz * d[2]).max(0.);
                    let (qx, qy, qz) = (px - d[0] * t, py - d[1] * t, pz - d[2] * t);
                    let v = r0 + (r1 - r0) * t / len - (qx * qx + qy * qy + qz * qz).sqrt() + 0.22 * self.g.w.n.n3(i as f64 * 0.4, j as f64 * 0.4, k as f64 * 0.4);
                    if v <= -0.9 {
                        continue;
                    }
                    let Some(q) = self.vol.at(i, j, k) else { continue };
                    let was = self.vol.r[q];
                    if if self.vol.v[q] as i32 == NONE { v <= 0. } else { was == 0 || v * 127. <= was as f64 } {
                        continue;
                    }
                    self.vol.rock(i, j, k, if v > 0. { id } else { AIR }, v);
                }
            }
        }
    }

    /// A dragon's bed.
    fn lair(&mut self) {
        let (cx, cz) = (self.x as f64 + 0.5, self.z as f64 + 0.5);
        let gap = self.r.next() * 6.283;
        for i in 0..15 {
            let a = i as f64 * 0.4189 + self.r.next() * 0.2;
            let off = remainder(a - gap, 6.283).abs();
            if off < 0.52 || (off - 2.7).abs() < 0.24 {
                continue;
            }
            let d = self.r0 as f64 - 0.5 + self.r.next() * 2.;
            let (x, z) = (cx + cos(a) * d, cz + sin(a) * d);
            let from = [x, self.hill.at(x as i32, z as i32) - 2., z];
            let len = 6. + self.r.next() * 6.;
            let thick = 1.7 + self.r.next() * 0.6;
            let id = if self.r.next() < 0.4 { SLATE } else { STONE };
            self.rod(from, [cos(a) * 0.45, 1., sin(a) * 0.45], len, thick, 0.35, id);
        }
        self.s.bed = Some([cx, self.hill.at(self.x, self.z) + 0.1, cz]);
        use prop::*;
        let all = [BONEPILE, BONEPILE, VASES, RACK, BONEPILE, CRATE, GOODS, STATUE, BARREL, BONEPILE, HARP, SACKS];
        for (i, id) in all.into_iter().enumerate() {
            let a = i as f64 * 0.5236 + self.r.next() * 0.3;
            let d = if i % 3 == 0 { 6.5 } else { 7.6 + self.r.next() * 3. };
            let side = self.r.n(4);
            let v = at(id, side, self.r.n(16));
            self.put(round(cos(a) * d), round(sin(a) * d), v);
        }
        let a = gap + std::f64::consts::PI;
        let mut near = |off: f64, d: f64, v| self.put(round(cos(a + off) * d), round(sin(a + off) * d), v);
        let chest = near(0., 5., CHEST);
        near(0.5, 5., CHEST);
        near(-0.5, 5.4, M_GOLD);
        near(-0.9, 5., CHEST);
        self.s.chest = Some(chest);
    }

    /// The star forge.
    fn forge(&mut self) {
        let top = self.top;
        for z in -8i32..=8 {
            for x in -8i32..=8 {
                let d = hypot(x as f64, z as f64);
                if d > 8.3 {
                    continue;
                }
                let id = if d < 1.6 {
                    RUNESTONE
                } else if d > 7.2 || d > 3.6 && d < 4.6 {
                    BR_SLATE
                } else if (x == 0 || z == 0 || x.abs() == z.abs()) && d > 4. {
                    RUNESTONE
                } else {
                    MARBLE
                };
                for y in 1..=3 {
                    self.set(x, top - y, z, if y == 1 { id } else { COBBLE });
                }
                for y in 0..5 {
                    self.set(x, top + y, z, AIR);
                }
            }
        }
        for i in 0..8 {
            let a = i as f64 * 0.7854 + 0.3927;
            let (x, z) = (round(cos(a) * 7.6), round(sin(a) * 7.6));
            let h = if i % 2 == 0 { 7 } else { 3 + self.r.n(3) };
            self.set(x, top, z, BR_SLATE);
            for y in 1..h {
                self.set(x, top + y, z, self.sh(BR_SLATE, S_PILLAR));
            }
            if h == 7 {
                self.set(x, top + 7, z, M_COPPER);
                self.set(x, top + 8, z, LAMP);
            }
        }
        for z in -1..=1 {
            for x in -1..=1 {
                self.set(x, top, z, if x == 0 && z == 0 { RUNESTONE } else { self.sh(BR_SLATE, S_SLAB) });
            }
        }
        let (sx, sz) = (self.x, self.z);
        self.set(0, top + 1, 0, at(prop::ALTAR, 3, 0));
        self.s.altar = Some([sx, top + 1, sz]);
        for (x, z, v) in [
            (4, 0, at(prop::ANVIL, 0, 0)),
            (4, 2, at(prop::GRINDSTONE, 0, 0)),
            (-4, -2, FURNACE),
            (-4, -1, at(prop::BRAZIER, 1, 0)),
            (-4, 1, at(prop::LECTERN, 1, 0)),
            (0, -5, CHEST),
            (1, -5, at(prop::CRATE, 3, 0)),
            (3, -4, at(prop::RACK, 3, 0)),
        ] {
            self.set(x, top, z, v);
        }
        self.s.book = Some([sx - 4, top, sz + 1]);
        self.s.chest = Some([sx, top, sz - 5]);
        for (x, z) in [(-5, -4), (-5, 3), (5, -3), (5, 3)] {
            self.set(x, top, z, BR_SLATE);
            self.s.posts.push([(sx + x) as f64 + 0.5, (top + 1) as f64, (sz + z) as f64 + 0.5, atan2(-x as f64, -z as f64)]);
        }
        for i in 0..6 {
            let a = i as f64 * 1.05 + self.r.next() * 0.5;
            let d = self.r0 as f64 + self.r.next() * 2.;
            let (x, z) = (sx as f64 + 0.5 + cos(a) * d, sz as f64 + 0.5 + sin(a) * d);
            let from = [x, self.hill.at(x as i32, z as i32) - 1.4, z];
            let len = 2.4 + self.r.next() * 2.4;
            self.rod(from, [cos(a) * 0.3, 1., sin(a) * 0.3], len, 1.3, 0.5, if i % 2 == 0 { STARMETAL } else { SLATE });
        }
        self.s.who = self.r.n(PEOPLE);
    }

    /// The garden of the sage.
    fn sage(&mut self) {
        let top = self.top;
        // a pavilion with a floor of cherry wood and a roof whose corners point at the sky
        let bz = -4;
        for z in -3i32..=3 {
            for x in -4i32..=4 {
                self.set(x, top - 1, bz + z, COBBLE);
                self.set(x, top - 2, bz + z, COBBLE);
                for y in 0..5 {
                    self.set(x, top + y, bz + z, AIR);
                }
                self.set(x, top, bz + z, self.sh(if x.abs() == 4 || z.abs() == 3 { BR_STONE } else { P_CHERRY }, S_SLAB));
            }
        }
        for s in [-1, 1] {
            for z in [-2, 2] {
                for y in 0..4 {
                    self.set(s * 3, top + y, bz + z, if y == 0 { BR_STONE } else { self.sh(LOG_CHERRY, S_PILLAR) });
                }
            }
        }
        for x in -2i32..=2 {
            for y in 0..4 {
                let v = match y {
                    0 => BR_STONE,
                    3 => LOG_CHERRY,
                    _ if x.abs() == 1 => self.sh(GLASS, S_PANEL_X),
                    _ => PLASTER,
                };
                self.set(x, top + y, bz - 2, v);
            }
        }
        for s in [-1, 1] {
            for z in -1..=1 {
                self.set(s * 3, top + 3, bz + z, LOG_CHERRY);
                if z == 0 {
                    self.set(s * 3, top + 2, bz, at(prop::BANNER, if s > 0 { 0 } else { 1 }, 6));
                }
            }
        }
        for x in -2..=2 {
            self.set(x, top + 3, bz + 2, LOG_CHERRY);
        }
        let mut b = Blueprint::default();
        b.hip(&self.g.w.facts, [-4, 4, -3, 3], 0, ROOF_TEAL, true);
        for q in b.cells {
            self.set(q[0], top + 4 + q[1], bz + q[2], q[3]);
        }
        let (sx, sz) = (self.x, self.z);
        self.set(0, top + 1, bz - 1, at(prop::RUG, 3, 6));
        self.set(-2, top + 1, bz, at(prop::TABLE, 1, 0));
        self.set(-2, top + 1, bz - 1, SHELF);
        self.set(2, top + 1, bz - 1, CHEST);
        self.s.chest = Some([sx + 2, top + 1, sz + bz - 1]);
        for s in [-1, 1] {
            self.set(s * 2, top + 1, bz + 2, AIR);
            self.set(s * 2, top + 2, bz + 2, AIR);
        }
        // a place to sit at the edge, a bell for the wind, a path between stones
        self.s.altar = Some([sx, top, sz + 8]);
        for (x, z, v) in [
            (0, 8, at(prop::RUG, 3, 1)),
            (-5, 3, at(prop::BELL, 1, 0)),
            (4, 4, at(prop::CAULDRON, 3, 0)),
            (5, 5, at(prop::LOGPILE, 0, 0)),
            (-5, 6, at(prop::LAMPPOST, 3, 0)),
            (5, 1, at(prop::LAMPPOST, 3, 0)),
        ] {
            self.set(x, top, z, v);
        }
        for z in 0..=7 {
            self.set(if z & 2 == 0 { 0 } else { 1 }, top - 1, z, COBBLE);
        }
        self.s.posts.push([sx as f64 + 0.5, top as f64 + 0.1, sz as f64 + 8.5, 0.]);
        // a cherry tree that has no business blooming at this height
        let (tx, tz) = (-8, -1);
        let ty = self.hill.floor(sx + tx, sz + tz);
        for y in -1..5 {
            self.set(tx + if y > 2 { 1 } else { 0 }, ty + y, tz, T_CHERRY);
        }
        for y in 3..=7 {
            for z in -3..=3 {
                for x in -3..=3 {
                    let d = ((x * x + z * z) as f64 + ((y - 5) * (y - 5)) as f64 * 2.2).sqrt();
                    if d < 3.3 + 0.5 * self.g.w.n.n3(x as f64 * 0.5, y as f64 * 0.5, z as f64 * 0.5)
                        && let Some(i) = self.vol.at(sx + tx + 1 + x, ty + y, sz + tz + z)
                        && matches!(self.vol.v[i] as i32, AIR | NONE)
                    {
                        self.set(tx + 1 + x, ty + y, tz + z, L_CHERRY);
                    }
                }
            }
        }
        let grow = [MOONBLOOM, FL_BLUE, FL_WHITE, FERN, FL_RED, HEATHER, TALLGRASS, TALLGRASS, FL_WHITE];
        for _ in 0..90 {
            let a = self.r.next() * 6.283;
            let d = 2. + self.r.next() * (self.r0 - 2) as f64;
            let (x, z) = (round(cos(a) * d), round(sin(a) * d));
            let y = self.hill.floor(sx + x, sz + z);
            if x.abs() < 6 && z < 1 && z > -9 || x.abs() < 2 {
                continue;
            }
            let (Some(q), Some(u)) = (self.vol.at(sx + x, y, sz + z), self.vol.at(sx + x, y - 1, sz + z)) else { continue };
            if self.vol.v[q] as i32 != AIR || self.vol.v[u] as i32 != GRASS {
                continue;
            }
            let v = grow[self.r.n(9) as usize];
            self.set(x, y, z, v);
        }
        for s in [-1, 1] {
            for y in 0..5 {
                self.set(s * 4, top + y, 8, if y == 4 { at(prop::PENNANT, 3, if s < 0 { 1 } else { 3 }) } else { self.sh(LOG_CHERRY, S_FENCE) });
            }
        }
    }
}
