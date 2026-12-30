//! Floating islands: Isles.java. Pieces torn out of the land, with broken rock layers, hanging spires, loose rubble and ponds that spill over the rim.
use crate::blocks::*;
use crate::cover::{BADLANDS, ELDER, GLADE, MARSH};
use crate::ecology::{HABITATS, Kind};
use crate::exact::{cos, hypot, pow, sin};
use crate::gen_rng::Rng;
use crate::grove::{Put, Tree, round};
use crate::land::{SEA, clamp, lerp};
use crate::noise::ss;
use crate::rivers::FALL;
use crate::terrain::crag;
use crate::world::{Cell, Col, Walker, World};
use std::sync::Arc;

const CELL: f64 = 340.;
/// How far the rock of an isle may reach from its middle.
const FAR: f64 = 120.;
const WIND: f64 = 5.5;
/// Rock masses looked at in one column at most.
const MASSES: usize = 40;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Plain,
    Crag,
    Split,
    Ruin,
}

/// One rock mass: how far its top lies below the turf (or its own height when loose), and how pointed it is.
struct Lobe {
    x: f64,
    z: f64,
    r: f64,
    deep: f64,
    top: f64,
    pow: f64,
    loose: bool,
}

#[derive(Default)]
struct Brook {
    /// lip, direction, half width, level
    x: f64,
    z: f64,
    dx: f64,
    dz: f64,
    w: f64,
    level: f64,
    /// the pond it springs from
    sx: f64,
    sz: f64,
    sr: f64,
    /// height at which it lands, and the pool dug for it on dry ground
    land: f64,
    px: f64,
    pz: f64,
    pr: f64,
    pl: f64,
}

pub struct Isle {
    x: f64,
    y: f64,
    z: f64,
    r: f64,
    reach: f64,
    peak: f64,
    tx: f64,
    tz: f64,
    px: f64,
    pz: f64,
    ca: f64,
    sa: f64,
    pub lo: i32,
    pub hi: i32,
    shape: Shape,
    bio: i32,
    seed: i32,
    lobes: Vec<Lobe>,
    rim: [f64; 48],
    trees: Vec<Tree>,
    brook: Option<Brook>,
    /// rising wind: place, and height of the ground
    wind: Option<[f64; 3]>,
}

/// What was looked up about a column of an isle.
#[derive(Default)]
pub struct Scan {
    act: Vec<(usize, f64)>,
    surf: f64,
    small: f64,
    cut: f64,
    pub wet: f64,
    /// After at: height of the surface above the point, and how deep the point lies in its rock mass (0 to 1).
    pub top: f64,
    pub deep: f64,
}

fn close(x: f64, z: f64, x0: i32, z0: i32, m: f64) -> bool {
    let side = CS as f64;
    x > x0 as f64 - m && z > z0 as f64 - m && x < x0 as f64 + side + m && z < z0 as f64 + side + m
}

impl World {
    pub fn isles_near(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> Vec<Arc<Isle>> {
        let q = rad + FAR;
        let span = |v: f64| ((v - q) / CELL).floor() as i32..=((v + q) / CELL).floor() as i32;
        let mut out = Vec::new();
        for i in span(x) {
            for j in span(z) {
                if let Some(s) = self.isle_of(m, (i, j))
                    && hypot(s.x - x, s.z - z) < rad + s.reach
                {
                    out.push(s);
                }
            }
        }
        out
    }

    fn isle_of(&self, m: &mut Walker, k: Cell) -> Option<Arc<Isle>> {
        self.isles.get(k).unwrap_or_else(|| {
            let s = self.build_isle(m, k).map(Arc::new);
            self.isles.put(k, s, usize::MAX)
        })
    }

    /// Does a brook of an isle land here, or does the wind rise here?
    pub fn in_pool(&self, m: &mut Walker, x: f64, z: f64) -> bool {
        self.isles_near(m, x, z, 4.).iter().any(|s| {
            s.brook.as_ref().is_some_and(|b| b.pr > 0. && hypot(x - b.px, z - b.pz) < b.pr * 1.4 + 1.) || s.wind.is_some_and(|w| w[2] > 0. && hypot(x - w[0], z - w[1]) < WIND)
        })
    }

    fn build_isle(&self, m: &mut Walker, (gx, gz): Cell) -> Option<Isle> {
        let n = &self.n;
        if n.hash(gx, gz, 191) > self.style.isles {
            return None;
        }
        let rng = &mut Rng((n.hash(gx, gz, 192) * 2147483647.) as i32 as u32);
        let r = 9. + 46. * pow(rng.next(), 2.2);
        let x = (gx as f64 + 0.2 + 0.6 * rng.next()) * CELL;
        let z = (gz as f64 + 0.2 + 0.6 * rng.next()) * CELL;
        let seed = rng.index(9000) as i32;
        let k = rng.next();
        if hypot(x, z) < 60. + r {
            return None;
        }
        let shape = if r < 14. || k < 0.34 {
            Shape::Plain
        } else if k < 0.60 {
            Shape::Crag
        } else if k < 0.80 {
            Shape::Split
        } else {
            Shape::Ruin
        };
        let deep = r * (0.85 + 0.65 * rng.next()) * if r < 14. { 1.45 } else { 1. };
        let mut lobes = vec![Lobe { x, z, r: r * 0.80, deep, top: 0., pow: 0.62, loose: false }];
        let around = |a: f64, q: f64| (x + cos(a) * q, z + sin(a) * q);
        let count = 2 + rng.index(4) as i32;
        let a0 = rng.index(360) as f64;
        for i in (1..=count).rev() {
            let a = a0 * 0.01745 + i as f64 * 6.283 / count as f64 + (rng.next() - 0.5) * 0.9;
            let (x, z) = around(a, r * (0.42 + 0.34 * rng.next()));
            lobes.push(Lobe { x, z, r: r * (0.30 + 0.28 * rng.next()), deep: deep * (0.34 + 0.52 * rng.next()), top: 0., pow: 0.55 + 0.5 * rng.next(), loose: false });
        }
        for _ in 0..3 + (r / 9.) as i32 {
            // hanging spires
            let a = rng.next() * 6.283;
            let q = r * 0.58 * rng.next().sqrt();
            let e = q / r;
            let (x, z) = around(a, q);
            lobes.push(Lobe { x, z, r: (r * (0.11 + 0.15 * rng.next())).max(2.2), deep: deep * (1.02 - 0.5 * e) * (0.72 + 0.46 * rng.next()), top: -deep * 0.16, pow: 1.05, loose: false });
        }
        for _ in 0..3 + rng.index(5) as i32 + (r / 14.) as i32 {
            // rubble that broke off
            let a = rng.next() * 6.283;
            let q = r * (1.12 + 0.62 * rng.next()) + 2.;
            let e = 1.4 + (r * 0.11 + 1.) * rng.next() * rng.next() * 1.7;
            let (x, z) = around(a, q);
            lobes.push(Lobe { x, z, r: e, deep: e * (1.3 + 1.1 * rng.next()), top: (rng.next() * 1.15 - 0.85) * deep * 0.7, pow: 0.8, loose: true });
        }
        let (mut reach, mut deepest) = (0f64, 0f64);
        for q in &lobes {
            reach = reach.max(hypot(q.x - x, q.z - z) + q.r * 1.45 + 2.);
            deepest = deepest.max(q.deep - q.top);
        }
        let mut c = Col::DRY;
        let (mut mh, mut bio) = (SEA, 0);
        for i in 0..19 {
            let (x, z) = around(i as f64 * 2.4, reach * (i as f64 / 18.).sqrt());
            self.column(m, x, z, &mut c);
            mh = mh.max(c.h + c.mm * 9.);
            if i == 0 {
                bio = if c.mm > 0.45 { 8 } else { c.bio };
            }
        }
        let y = (SEA + 58. + 130. * pow(rng.next(), 1.4)).max(mh + deepest + 15.).floor();
        let lo = (y - deepest - 6.) as i32;
        let peak = if shape == Shape::Crag { r * (0.62 + 0.4 * rng.next()) } else { 0. };
        let hi = (y + peak * 1.2 + 9.) as i32;
        if hi > H as i32 - 34 {
            return None;
        }
        lobes.iter_mut().filter(|q| q.loose).for_each(|q| q.top += y);
        let a = rng.next() * 6.283;
        let (ca, sa) = (cos(a), sin(a));
        let t = (rng.next() - 0.5) * 0.16;
        let (px, pz) = (x + ca * r * 0.26, z + sa * r * 0.26);
        let mut s = Isle { x, y, z, r, reach, peak, tx: -sa * t, tz: ca * t, px, pz, ca, sa, lo, hi, shape, bio, seed, lobes, rim: [0.; 48], trees: Vec::new(), brook: None, wind: None };
        self.rim(&mut s);
        if shape != Shape::Crag && r > 13. || r > 24. {
            s.brook = self.brook(m, &s, rng);
        }
        s.wind = self.wind(m, &s, rng);
        if s.brook.is_some() {
            self.rim(&mut s);
        }
        self.plant(m, &mut s, rng);
        Some(s)
    }

    fn rim(&self, s: &mut Isle) {
        let mut c = Scan::default();
        for i in 0..48 {
            let a = i as f64 * 6.28318 / 48.;
            let (x, z) = (cos(a), sin(a));
            let mut q = s.r * 1.35;
            while q > 1. {
                let (px, pz) = (s.x + x * q, s.z + z * q);
                if s.column(self, &mut c, px, pz, false) != 0 {
                    let y = c.surf - 1.7;
                    if s.at(self, &mut c, px, y, pz, false) > 0. {
                        break;
                    }
                }
                q -= 0.5;
            }
            s.rim[i] = q;
        }
    }

    fn brook(&self, m: &mut Walker, s: &Isle, rng: &mut Rng) -> Option<Brook> {
        if rng.next() > 0.72 {
            return None;
        }
        let a0 = rng.index(48);
        let mut best_d = 9.;
        let mut found = None;
        let mut c = Col::DRY;
        for i in 0..24 {
            let k = (a0 + i * 2) % 48;
            let a = k as f64 * 6.28318 / 48.;
            let (dx, dz) = (cos(a), sin(a));
            let (x, z) = (s.x + dx * s.rim[k], s.z + dz * s.rim[k]);
            let back = (s.rim[k] * 0.62).min(15.);
            if s.shape == Shape::Crag && dx * s.ca + dz * s.sa > -0.2 {
                continue;
            }
            let mut ok = true;
            let mut q = -back - 5.;
            while q < 2. && ok {
                self.column(m, x + dx * q, z + dz * q, &mut c);
                ok = c.wl < 0. && c.h > SEA + 1. && c.edge > 3.;
                q += 2.5;
            }
            if !ok {
                continue;
            }
            let drop = s.y - SEA;
            let (px, pz) = (x + dx * (1.5 + drop * 0.012), z + dz * (1.5 + drop * 0.012));
            self.column(m, px, pz, &mut c);
            let land = if c.wl >= 0. {
                c.wl
            } else if c.h < SEA - 1. {
                SEA - 0.12
            } else {
                0.
            };
            let (mut pr, mut pl, mut d) = (0., 0., 0.);
            if land == 0. {
                if c.mm > 0.3 || c.edge < 16. || c.h < SEA + 3. {
                    continue;
                }
                pr = 4.2 + s.r * 0.07;
                let (mut lo, mut hi) = (c.h, c.h);
                for q in 0..14 {
                    let a = q as f64 * 0.449;
                    self.column(m, px + cos(a) * pr * 1.25, pz + sin(a) * pr * 1.25, &mut c);
                    lo = lo.min(c.h);
                    hi = hi.max(c.h);
                }
                d = hi - lo;
                pl = if lo.floor() + 0.5 > lo - 0.05 { lo - 0.2 } else { lo - 0.1 };
                if d > 2.6 || d >= best_d || !self.clear(m, px, pz, 20.) {
                    continue;
                }
            }
            best_d = d;
            found = Some(Brook {
                x,
                z,
                dx,
                dz,
                w: 0.85 + s.r * 0.020,
                level: s.y + 0.6,
                sx: x - dx * back,
                sz: z - dz * back,
                sr: 2.4 + s.r * 0.065,
                land: if land == 0. { pl } else { land },
                px,
                pz,
                pr,
                pl,
            });
            if d < 0.8 {
                break;
            }
        }
        found
    }

    fn wind(&self, m: &mut Walker, s: &Isle, rng: &mut Rng) -> Option<[f64; 3]> {
        let a0 = rng.index(48);
        let mut c = Col::DRY;
        for i in 0..48 {
            let k = (a0 + i * 7) % 48;
            let a = k as f64 * 6.28318 / 48.;
            let q = s.rim[k] + WIND + 2.5;
            let (x, z) = (s.x + cos(a) * q, s.z + sin(a) * q);
            if s.brook.as_ref().is_some_and(|b| hypot(x - b.px, z - b.pz) < 14.) {
                continue;
            }
            let free = !s.lobes.iter().any(|l| l.loose && hypot(l.x - x, l.z - z) < l.r * 1.4 + WIND);
            self.column(m, x, z, &mut c);
            if !free || c.h < SEA + 2. || c.edge < 9. || c.mm > 0.5 {
                continue;
            }
            let h = c.h;
            self.column(m, x + 3., z, &mut c);
            let e = (c.h - h).abs();
            self.column(m, x, z + 3., &mut c);
            if e.max((c.h - h).abs()) <= 2.4 {
                return Some([x, z, h]);
            }
        }
        None
    }

    fn plant(&self, m: &mut Walker, s: &mut Isle, rng: &mut Rng) {
        let mut o = Col::DRY;
        self.column(m, s.x, s.z, &mut o);
        let thick = clamp(o.tree, 0.08, 0.9);
        let want = (s.r * s.r * 0.030 * (0.25 + thick)) as usize + 1;
        let mut c = Scan::default();
        for _ in 0..want * 2 {
            if s.trees.len() >= want {
                break;
            }
            let a = rng.next() * 6.283;
            let q = rng.next().sqrt() * 0.93;
            let k = (a / 6.28318 * 48.) as usize % 48;
            let (x, z) = ((s.x + cos(a) * q * s.rim[k]).floor() as i32, (s.z + sin(a) * q * s.rim[k]).floor() as i32);
            let (px, pz) = (x as f64 + 0.5, z as f64 + 0.5);
            if s.column(self, &mut c, px, pz, false) == 0 {
                continue;
            }
            let h = c.surf;
            let middle = hypot(x as f64 - s.x, z as f64 - s.z);
            if c.wet < 1.6 || s.shape == Shape::Ruin && middle < 9. {
                continue;
            }
            s.column(self, &mut c, px + 1., pz, false);
            let mut e = (c.surf - h).abs();
            s.column(self, &mut c, px, pz + 1., false);
            e = e.max((c.surf - h).abs());
            if e > 0.85 {
                continue;
            }
            let y = s.ground(self, &mut c, x, z);
            if y < 0 || s.trees.iter().any(|t| (t.x - x).abs() + (t.z - z).abs() < 5) {
                continue;
            }
            let p = rng.next();
            let seed = rng.index(1000000) as i32;
            let either = |a, share, b| if p < share { a } else { b };
            let kind = match s.bio {
                0 | 19 | 1 => either(Kind::Oak, 0.6, Kind::Birch),
                2 => either(Kind::Autumn, 0.85, Kind::Birch),
                3 => Kind::Cherry,
                4 | BADLANDS => either(Kind::Acacia, 0.5, Kind::Cactus),
                5 => Kind::Acacia,
                6 => either(Kind::Jungle, 0.5, Kind::Joak),
                MARSH => Kind::Willow,
                ELDER => either(Kind::Joak, 0.7, Kind::Oak),
                GLADE => either(Kind::Shroom, 0.75, Kind::Birch),
                _ => Kind::Pine,
            };
            let mut t = Tree::new(kind, x, y, z, seed);
            if self.style.ecology {
                let cold = s.bio == 7 || s.bio == 29 || y as f64 > SEA + 200.;
                t.kind = if cold { Kind::Pine } else { HABITATS[s.bio as usize].pick(p) };
                if t.kind == Kind::Giant || t.kind == Kind::Willow {
                    t.kind = HABITATS[13].pick(p);
                }
                if q > 0.8 || s.shape == Shape::Ruin && middle < 14. {
                    continue;
                }
                t.size(13, 0.5 + 0.45 * q, &self.n, 0, self.style.wilds);
                t.snowy = cold;
            }
            s.trees.push(t);
        }
    }
}

impl Isle {
    /// Highest solid voxel in a column, or -1.
    fn ground(&self, w: &World, c: &mut Scan, x: i32, z: i32) -> i32 {
        let (px, pz) = (x as f64 + 0.5, z as f64 + 0.5);
        if self.column(w, c, px, pz, true) == 0 {
            return -1;
        }
        let top = c.surf as i32 + 2;
        (0..8).map(|k| top - k).find(|&y| self.at(w, c, px, y as f64 + 0.5, pz, true) > 0.).unwrap_or(-1)
    }

    fn hill(&self, w: &World, c: &mut Scan, x: f64, z: f64) -> f64 {
        let (n, seed) = (&w.n, self.seed as f64);
        let mut h = self.y + 2.1 * n.n2(x * 0.034 + seed, z * 0.034) + 0.7 * n.n2(x * 0.11, z * 0.11 + seed) + self.tx * (x - self.x) + self.tz * (z - self.z);
        if self.peak > 0. {
            let p = 1. - hypot(x - self.px, z - self.pz) / (self.r * 0.62) + 0.22 * n.n2(x * 0.06 + 9., z * 0.06 + seed);
            if p > 0. {
                let e = 1. - n.n2(x * 0.085 + seed, z * 0.085).abs();
                h += self.peak * pow(p.min(1.), 1.35) * (0.55 + 0.6 * e * e);
            }
        }
        if self.shape == Shape::Split {
            h -= ss(-0.5, 0.5, self.side(w, x, z)) * (1.6 + self.r * 0.085);
        }
        c.wet = 99.;
        if let Some(b) = &self.brook {
            let (ax, az) = (x - b.x, z - b.z);
            let (along, off) = (ax * b.dx + az * b.dz, -ax * b.dz + az * b.dx);
            let len = hypot(b.sx - b.x, b.sz - b.z);
            let chan = if along < -len || along > 5. { 99. } else { (off - 0.9 * sin((along + len) * 0.42) * ss(0., 4., -along) * ss(0., 4., along + len)).abs() - b.w };
            let pond = hypot(x - b.sx, z - b.sz) / (1. + 0.22 * n.n2(x * 0.16, z * 0.16 + seed)) - b.sr;
            c.wet = chan.min(pond);
            h = lerp(h, b.level + 0.32, 1. - ss(1.2, 8., c.wet));
            if c.wet < 0. {
                h = b.level - (0.35 - c.wet * 0.75).min(1.5);
            }
        }
        h
    }

    fn side(&self, w: &World, x: f64, z: f64) -> f64 {
        let (n, seed) = (&w.n, self.seed as f64);
        (x - self.x) * self.ca + (z - self.z) * self.sa + self.r * 0.10 + 2.6 * n.n2(x * 0.07, z * 0.07 + seed) + 1.1 * n.n2(x * 0.2 + seed, z * 0.2)
    }

    /// Looks up everything about a column; gives how many rock masses can be met there.
    pub fn column(&self, w: &World, c: &mut Scan, x: f64, z: f64, loose: bool) -> usize {
        c.act.clear();
        let (ex, ez) = (x - self.x, z - self.z);
        if ex * ex + ez * ez > self.reach * self.reach {
            return 0;
        }
        let seed = self.seed as f64;
        let mut big = 0.;
        for (i, l) in self.lobes.iter().enumerate() {
            if l.loose && !loose || c.act.len() == MASSES {
                continue;
            }
            let (dx, dz) = (x - l.x, z - l.z);
            let q = dx * dx + dz * dz;
            let m = l.r * 1.42 + 1.5;
            if q > m * m {
                continue;
            }
            if c.act.is_empty() {
                big = w.n.n2(x * 0.052 + seed, z * 0.052) * 0.26;
                c.small = w.n.n2(x * 0.17, z * 0.17 + seed) * 0.11;
                c.surf = self.hill(w, c, x, z);
                c.cut = if self.shape == Shape::Split { self.side(w, x, z) } else { 99. };
            }
            c.act.push((i, q.sqrt() / l.r * (1. + if l.loose { c.small * 2.2 } else { big + c.small })));
        }
        c.act.len()
    }

    /// Density at a height of the current column, positive inside. rough adds cracks and ledges.
    pub fn at(&self, w: &World, c: &mut Scan, x: f64, y: f64, z: f64, rough: bool) -> f64 {
        let (mut best, mut loose) = (-9., false);
        for &(i, rel) in &c.act {
            let l = &self.lobes[i];
            let top = if l.loose { l.top + c.small * 6. } else { c.surf + l.top };
            let up = top - y;
            let t = up / l.deep;
            if up < -4. || t > 1.2 {
                continue;
            }
            let tt = clamp(t, 0., 1.);
            let prof = if l.pow == 1.05 { 1. - tt } else { pow(1. - tt, l.pow) };
            // the soil under the turf has crumbled away
            let notch = if up > 1.4 && up < 6.2 { 1. - (up - 3.8).abs() / 2.4 } else { 0. };
            let lat = (prof - rel) * l.r * 0.84 - notch.max(0.) * (l.r * 0.10).min(1.5) - (t - 1.).max(0.) * l.deep * 0.5;
            let d = lat.min(up);
            if d > best {
                best = d;
                c.top = if l.loose { l.top + c.small * 6. } else { c.surf };
                c.deep = t;
                loose = l.loose;
            }
        }
        let up = c.top - y;
        if !loose && c.cut < 98. {
            let gap = c.cut.abs() - (1.7 + self.r * 0.025 - up * 0.045).max(0.);
            if gap < best {
                best = gap;
            }
        }
        if rough && best > -3.4 && best < 3.4 && up > 0.7 {
            let more = best + crag(&w.n, x, y, z) * if loose { 0.45 } else { (0.5 + self.r / 34.).min(1.25) } * ss(0.7, 4.5, up);
            best = more.min(best.max(up));
        }
        best
    }

    /// What an isle is made of. depth counts solid voxels below the open air, up is how far the turf lies above, t the depth within the rock mass.
    #[allow(clippy::too_many_arguments)]
    pub fn rock(&self, w: &World, wet: f64, x: f64, y: f64, z: f64, depth: i32, ny: f64, up: f64, t: f64) -> u16 {
        let (n, seed, ecology) = (&w.n, self.seed as f64, w.style.ecology);
        let dry = self.bio == 4 || self.bio == BADLANDS || self.bio == 5;
        let cold = self.bio == 7 || ecology && self.bio == 29;
        let soil = 2.3 + 1.3 * n.n2(x * 0.12, z * 0.12 + seed);
        let brook = self.brook.is_some();
        if ecology && depth == 0 && !dry && !cold && up < 2. && y < SEA + 186. && ny > 0.62 && wet > 1. && wet < 3.6 {
            return MOSS;
        }
        if depth == 0 && up < 3. && ny > 0.42 {
            return if brook && wet < 0.9 {
                if n.n2(x * 0.3, z * 0.3) > 0. { STONE } else { SAND }
            } else if cold || y > SEA + 200. + 12. * n.n2(x * 0.08, z * 0.08) {
                SNOW
            } else if self.bio == 4 {
                SAND
            } else if self.bio == BADLANDS && n.n2(x * 0.06, z * 0.06) > 0.05 {
                REDROCK
            } else if ny < 0.6 {
                STONE
            } else {
                GRASS
            };
        }
        if up < soil && (self.shape != Shape::Crag || ny > 0.5 || y < self.y + 3.) {
            return if self.bio == 4 { SAND } else { DIRT };
        }
        if depth == 0 && ny > 0.55 && t < 0.6 && n.n2(x * 0.13 + 5., z * 0.13) > -0.15 {
            return if dry { REDROCK } else { MOSS };
        }
        if t > 0.28 && depth < 2 && t < 1.1 && n.n3(x * 0.23, y * 0.23, z * 0.23 + seed) > 0.66 {
            return SKYSILVER;
        }
        let q = (y + 2.6 * n.n2(x * 0.037, z * 0.037 + seed) + 0.7 * n.n2(x * 0.15, z * 0.15)) * 0.27;
        let h = n.hash(q.floor() as i32, self.seed, 7);
        let first = |of: &[(f64, u16)]| of.iter().find(|p| h < p.0).unwrap().1;
        if t > 0.72 {
            first(&[(0.55, SLATE), (2., SKYSTONE)])
        } else if dry {
            first(&[(0.46, REDROCK), (0.66, CLAY), (0.84, STONE), (2., SLATE)])
        } else {
            first(&[(0.44, STONE), (0.66, SLATE), (0.80, SKYSTONE), (0.90, CLAY), (2., STONE)])
        }
    }

    pub fn pooled(&self) -> bool {
        self.brook.as_ref().is_some_and(|b| b.pr > 0.)
    }

    /// Digs the pool a brook falls into, on otherwise dry land.
    pub fn pool(&self, w: &World, x: f64, z: f64, o: &mut Col) {
        let Some(b) = &self.brook else { return };
        if b.pr == 0. || o.wl >= 0. {
            return;
        }
        let d = hypot(x - b.px, z - b.pz) / (b.pr * (1. + 0.2 * w.n.n2(x * 0.19, z * 0.19)));
        if d > 2.4 {
            return;
        }
        let l = b.pl;
        if d < 1. {
            o.h = l - 0.35 - 2.4 * (1. - d * d);
            o.wl = l;
            o.near = l;
            o.edge = 0.;
            o.fx = 0.;
            o.fz = 0.;
            o.foam = clamp(1.1 - hypot(x - b.px, z - b.pz) / 3.4, 0., 1.);
        } else {
            o.h = lerp((l + 0.22).max(o.h.min(l + 0.8)), o.h, ss(1., 2.4, d));
            o.edge = o.edge.min((d - 1.) * b.pr);
        }
    }

    /// The brook that leaves this isle near a chunk, as a waterfall.
    pub fn fall(&self, x0: i32, z0: i32) -> Option<[f32; FALL]> {
        let b = self.brook.as_ref().filter(|b| close(b.x, b.z, x0, z0, 14.))?;
        Some([b.x, b.z, b.dx, b.dz, b.w, b.level, b.land, 1.].map(|v| v as f32))
    }

    /// Water of the brook: surface, current and foam of a column of the chunk, when there is any.
    pub fn stream(&self, w: &World, c: &mut Scan, px: f64, pz: f64) -> Option<[f64; 4]> {
        let b = self.brook.as_ref()?;
        if (px - b.sx).abs() + (pz - b.sz).abs() > 48. || self.column(w, c, px, pz, false) == 0 || c.wet >= 0.25 {
            return None;
        }
        let near = ss(12., 0., hypot(px - b.x, pz - b.z));
        let v = 0.35 + 1.5 * near;
        Some([b.level, b.dx * v * 32., b.dz * v * 32., 255. * clamp(near * 1.3 - 0.55, 0., 0.8)])
    }

    /// Roots, vines, crystals, ruins and trees.
    pub fn dress(&self, w: &World, c: &mut Scan, x0: i32, z0: i32, p: &mut impl Put) {
        let s = self;
        let r = &mut Rng(s.seed.wrapping_mul(31).wrapping_add(5) as u32);
        let dry = s.bio == 4 || s.bio == BADLANDS || s.bio == 7;
        let leaf = match s.bio {
            6 | ELDER => L_JUNGLE,
            3 => L_CHERRY,
            2 => L_AUTUMN,
            _ => L_WILLOW,
        };
        let rim = |a: f64| s.rim[(a / 6.28318 * 48.) as usize % 48];
        for _ in 0..(s.r * if dry { 0.5 } else { 1.1 }) as i32 + 3 {
            // roots
            let a = r.next() * 6.283;
            let q = rim(a) - 0.9;
            let len = 3. + r.next() * (3. + s.r * 0.16);
            let out = 0.9 + r.next() * 1.5;
            let th = 0.75 + r.next() * 0.35;
            let sw = r.next() * 6.;
            let (cx, cz) = (cos(a), sin(a));
            let (x, z) = (s.x + cx * q, s.z + cz * q);
            if !close(x, z, x0, z0, 8.) || s.column(w, c, x, z, false) == 0 {
                continue;
            }
            let y = c.surf - 1.3;
            let mut t = 0f64;
            while t <= 1. {
                let o = out * sin((t * 2.4).min(1.) * 1.57);
                let (px, pz) = (x + cx * o + cos(sw + t * 5.) * t * 0.9, z + cz * o + sin(sw + t * 5.) * t * 0.9);
                ball(p, px, y - len * pow(t, 1.3), pz, th * (1. - t * 0.55), ANCIENTWOOD);
                t += 0.45 / len;
            }
        }
        if !dry {
            for _ in 0..(s.r * 2.6) as i32 + 4 {
                let a = r.next() * 6.283;
                let q = rim(a) + 0.4 + r.next() * 0.9;
                let len = 2 + r.index(5 + (s.r * 0.25) as usize) as i32;
                let (x, z) = ((s.x + cos(a) * q).floor() as i32, (s.z + sin(a) * q).floor() as i32);
                if !close(x as f64, z as f64, x0, z0, 1.) || s.column(w, c, x as f64 + 0.5, z as f64 + 0.5, false) == 0 {
                    continue;
                }
                let y = (c.surf - 0.4) as i32;
                for k in 0..len {
                    p.put(x, y - k, z, leaf);
                }
            }
        }
        for l in &s.lobes {
            if l.loose || l.pow != 1.05 || !close(l.x, l.z, x0, z0, 8.) || w.n.hash(l.x as i32, l.z as i32, 3) >= 0.5 {
                continue;
            }
            let y = s.y + l.top - l.deep;
            let id = if w.n.hash(l.x as i32, l.z as i32, 4) < 0.6 { CRYSTAL_CYAN } else { CRYSTAL_PINK };
            let mut t = 0.;
            while t < 1. {
                ball(p, l.x, y + 2.6 - t * 4.6, l.z, 1.35 * (1. - t) + 0.25, id);
                t += 0.1;
            }
        }
        if s.shape == Shape::Ruin && close(s.x, s.z, x0, z0, 9.) {
            for i in 0..7 {
                let a = i as f64 * 6.283 / 7.;
                let (x, z) = (round(s.x + cos(a) * 5.4), round(s.z + sin(a) * 5.4));
                let y = s.ground(w, c, x, z);
                let h = 2 + r.index(5) as i32;
                if y < 0 {
                    continue;
                }
                p.put(x, y + 1, z, BR_MOSSY);
                for k in 2..=h {
                    p.put(x, y + k, z, MARBLE | S_PILLAR << 8);
                }
                if h > 4 {
                    p.put(x, y + h + 1, z, MARBLE);
                }
            }
            let (x, z) = (s.x as i32, s.z as i32);
            let y = s.ground(w, c, x, z);
            if y > 0 {
                p.put(x, y + 1, z, CHEST);
                p.put(x + 1, y + 1, z, MOONBLOOM);
            }
        }
        for t in &s.trees {
            if close(t.x as f64, t.z as f64, x0, z0, if w.style.ecology { t.reach as f64 } else { 10. }) {
                t.grow(p);
            }
        }
    }
}

fn ball(p: &mut impl Put, x: f64, y: f64, z: f64, r: f64, id: u16) {
    let a = (r + 0.6).ceil() as i32;
    let (x0, y0, z0) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
    for i in -a..=a {
        for j in -a..=a {
            for k in -a..=a {
                let (dx, dy, dz) = ((x0 + i) as f64 + 0.5 - x, (y0 + j) as f64 + 0.5 - y, (z0 + k) as f64 + 0.5 - z);
                let d = r - (dx * dx + dy * dy + dz * dz).sqrt();
                if d > -0.9 {
                    p.dens(x0 + i, y0 + j, z0 + k, id, d);
                }
            }
        }
    }
}
