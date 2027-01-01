//! Fills a chunk with rock, water, ore, plants and trees: Gen.generate. Buildings are laid between the two halves.
use crate::blocks::*;
use crate::build::facts::Facts;
use crate::build::plan::{About, FOLK, NONE, Plan, Vol};
use crate::build::settle::{Soil, target};
use crate::waters;
use crate::chasms::{halls, reach};
use crate::cover::{BADLANDS, ELDER, GLADE, MARSH, MOOR};
use crate::craters::Crater;
use crate::ecology;
use crate::exact::hypot;
use crate::gen_rng::Rng;
use crate::grove::{Put, Tree, round};
use crate::isles::{Isle, Scan};
use crate::land::{SEA, clamp};
use crate::noise::ss;
use crate::rivers::FALL;
use crate::rules::Rules;
use crate::terrain::{self, Column, LAT};
use crate::world::{Col, Walker, World};
use std::sync::Arc;

/// Columns looked at along one side: the chunk and one more all around.
pub const W: usize = CS + 2;
const VOX: usize = CS * CS * H;
const COLS: usize = CS * CS;
const FIELDS: i32 = 19;
const AROUND: [isize; 4] = [1, -1, W as isize, -(W as isize)];

/// What a column's neighbours say about it.
#[derive(Clone, Copy, Default)]
struct Lie {
    sx: f64,
    sz: f64,
    s: f64,
    a: f64,
    hollow: bool,
}

pub struct Chunk {
    pub cx: i32,
    pub cz: i32,
    pub t: Vec<u16>,
    pub d: Vec<i8>,
    pub tint: Vec<u8>,
    pub map: Vec<u8>,
    pub bio: Vec<u8>,
    pub level: Vec<i16>,
    pub flow: [Vec<i8>; 2],
    pub foam: Vec<u8>,
    pub falls: Vec<[f32; FALL]>,
    pub cols: Vec<Col>,
    lie: Vec<Lie>,
    lat: [Vec<f64>; 4],
    hold: Vec<i32>,
    /// Highest solid place there can be before trees and buildings.
    top: usize,
    deep: bool,
    isles: Vec<Arc<Isle>>,
    star: Option<Crater>,
    /// Kinds of the 256 blocks.
    kind: [u8; 256],
    walls: Vec<usize>,
    /// Who lives here, as in Chunk.npcs.
    pub folk: Vec<[i32; FOLK]>,
}

fn beside(k: usize, q: isize) -> usize {
    (k as isize + q) as usize
}
/// Index of a column among those looked at.
fn col(x: usize, z: usize) -> usize {
    x + 1 + (z + 1) * W
}
fn byte(v: f64) -> i32 {
    round(clamp(v, -1., 1.) * 127.)
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk {
            cx: 0,
            cz: 0,
            t: vec![0; VOX],
            d: vec![0; VOX],
            tint: vec![0; COLS * 3],
            map: vec![0; COLS * 3],
            bio: vec![0; COLS],
            level: vec![0; COLS],
            flow: [vec![0; COLS], vec![0; COLS]],
            foam: vec![0; COLS],
            falls: Vec::new(),
            cols: vec![Col::DRY; W * W],
            lie: vec![Lie::default(); W * W],
            lat: std::array::from_fn(|_| vec![0.; LAT]),
            hold: Vec::new(),
            top: 0,
            deep: false,
            isles: Vec::new(),
            star: None,
            kind: [0; 256],
            walls: Vec::new(),
            folk: Vec::new(),
        }
    }

    fn kind(&self, i: usize) -> u8 {
        self.kind[(self.t[i] & 255) as usize]
    }

    fn pixel(&mut self, ci: usize, c: [f64; 3], shade: f64) {
        for q in 0..3 {
            self.map[ci * 3 + q] = clamp(c[q] * shade, 0., 255.) as u8;
        }
    }

    /// Everything up to the roads and landmarks: ready for buildings.
    pub fn ground(&mut self, w: &World, m: &mut Walker, rules: &Rules, cx: i32, cz: i32, cubic: bool) {
        (self.cx, self.cz) = (cx, cz);
        self.kind.copy_from_slice(&rules.kind[..256]);
        self.t.fill(AIR);
        self.d.fill(-127);
        self.map.fill(0);
        self.walls.clear();
        let (x0, z0) = (cx * 32, cz * 32);
        let mid = [(x0 + 16) as f64, (z0 + 16) as f64];
        for j in 0..W {
            for i in 0..W {
                w.column(m, (x0 + i as i32 - 1) as f64 + 0.5, (z0 + j as i32 - 1) as f64 + 0.5, &mut self.cols[i + j * W]);
            }
        }
        self.isles = w.isles_near(m, mid[0], mid[1], 32.);
        self.star = w.crater_near(m, mid[0], mid[1], 24.);
        for j in 0..W {
            for i in 0..W {
                let (x, z, o) = ((x0 + i as i32) as f64 - 0.5, (z0 + j as i32) as f64 - 0.5, &mut self.cols[i + j * W]);
                for s in self.isles.iter().filter(|s| s.pooled()) {
                    s.pool(w, x, z, o);
                }
                if let Some(c) = &self.star {
                    c.shape(w, x, z, o);
                }
            }
        }
        let mh = self.shores(cubic);
        let chasms = w.chasms_near(m, mid[0], mid[1], 92.);
        self.deep = !chasms.is_empty();
        self.rock(w, rules, mh, &chasms);
        self.ores(w, mh);
        if w.style.frontier {
            w.frontier(m, rules, self);
        }
        self.falls = w.falls(m, x0, z0);
        self.falls.extend(self.isles.iter().filter_map(|s| s.fall(x0, z0)));
    }

    /// Shapes the banks between waters and dry land; gives how high the land reaches.
    fn shores(&mut self, cubic: bool) -> f64 {
        let cols = &mut self.cols;
        let inner = || (0..COLS).map(|i| (i, col(i % CS, i / CS)));
        // where two waters of different height would touch, the higher one gets a bank
        let higher = |cols: &[Col], k: usize| {
            let o = &cols[k];
            !(o.wl < SEA || o.fall > 0.)
                && AROUND.iter().any(|&q| {
                    let n = &cols[beside(k, q)];
                    n.wl >= 0. && n.fall == 0. && o.wl - n.wl > 0.85
                })
        };
        let bank: Vec<usize> = inner().map(|(_, k)| k).filter(|&k| higher(cols, k)).collect();
        for k in bank {
            let o = &mut cols[k];
            o.h = o.wl + 0.35;
            o.wl = -1.;
            o.fx = 0.;
            o.fz = 0.;
            o.foam = 0.;
            o.edge = 0.5;
        }
        for (_, k) in inner() {
            if cols[k].wl >= 0. {
                continue;
            }
            for q in AROUND {
                let n = cols[beside(k, q)];
                if n.wl < 0. || n.fall != 0. {
                    continue;
                }
                let o = &mut cols[k];
                // banks stay free of crags and caves
                o.edge = o.edge.min(1.);
                if o.h < n.wl + 0.06 {
                    o.h = if o.h < n.wl - 0.05 { n.wl + 0.3 } else { n.wl + 0.08 };
                }
                if cubic {
                    o.h = o.h.max(n.wl.ceil() - 0.45);
                }
            }
        }
        // up to here a column has to hold the water next to it, so no cave may open there
        self.hold.clear();
        if cubic {
            for o in cols.iter_mut().filter(|o| o.wl >= 0. && o.fall == 0.) {
                // at least one block of water
                o.h = o.h.min(o.wl.ceil() - 0.55);
            }
            self.hold.extend(inner().map(|(_, k)| AROUND.iter().map(|&q| &cols[beside(k, q)]).filter(|n| n.wl >= SEA && n.fall == 0.).fold(0, |a, n| a.max(n.wl.ceil() as i32))));
        }
        let mut mh = 0f64;
        for (_, k) in inner() {
            let (sx, sz) = ((cols[k + 1].h - cols[k - 1].h) * 0.5, (cols[k + W].h - cols[k - W].h) * 0.5);
            let s = (sx * sx + sz * sz).sqrt();
            let o = &cols[k];
            let a = (o.mm * 5.5 + clamp(s - 0.7, 0., 1.2) * 4.) * ss(2., 16., o.edge);
            self.lie[k] = Lie { sx, sz, s, a, hollow: false };
            mh = mh.max(o.h + a).max(o.wl.max(o.fall));
        }
        mh
    }

    fn water(&mut self, i: usize, k: usize) {
        let o = &self.cols[k];
        if o.wl < 0. {
            self.level[i] = 0;
            self.flow[0][i] = 0;
            self.flow[1][i] = 0;
            self.foam[i] = 0;
            return;
        }
        self.level[i] = round(o.wl * 64.) as i16;
        self.flow[0][i] = round(clamp(o.fx, -3.9, 3.9) * 32.) as i8;
        self.flow[1][i] = round(clamp(o.fz, -3.9, 3.9) * 32.) as i8;
        self.foam[i] = round(clamp(o.foam, 0., 1.) * 255.) as u8;
    }

    fn rock(&mut self, w: &World, rules: &Rules, mh: f64, chasms: &[[f64; 3]]) {
        let n = &w.n;
        let ecology = w.style.ecology;
        let (x0, z0) = (self.cx * 32, self.cz * 32);
        let yg = (H as i32 - 6).min((SEA as i32 + 1).max((mh + 2.).ceil() as i32)) as usize;
        let ny = terrain::LY.min((yg >> 2) + 3);
        let top = self.isles.iter().fold(yg, |a, s| a.max((H - 6).min(s.hi.max(0) as usize)));
        self.top = top;
        let [a, b, c, d] = &mut self.lat;
        terrain::lattice(n, x0, z0, ny, [a, b, c, d]);
        let isles = std::mem::take(&mut self.isles);
        let (mut raw, mut ext) = ([0f64; H + 2], [0u8; H + 2]);
        let mut sky = [None; H + 2];
        let mut scan = Scan::default();
        for ci in 0..COLS {
            let (x, z) = (ci % CS, ci / CS);
            let k = col(x, z);
            let o = self.cols[k];
            let lie = &mut self.lie[k];
            let (wx, wz, base) = (x0 + x as i32, z0 + z as i32, ci * H);
            let (fx, fz) = (wx as f64, wz as f64);
            let (px, pz) = (fx + 0.5, fz + 0.5);
            let colour = [o.r as i32 as f64, o.g as i32 as f64, o.b as i32 as f64];
            for q in 0..3 {
                self.tint[ci * 3 + q] = colour[q] as i32 as u8;
            }
            self.bio[ci] = if o.mm > 0.45 {
                9
            } else if o.land < 0.5 || o.h < SEA + 2. && o.land < 0.97 {
                10
            } else {
                o.bio as u8
            };
            let inv = if o.edge <= 1. { 1. } else { 1. / (1. + (lie.s * lie.s).min(36.)).sqrt() };
            let rough = (clamp(lie.s - 0.60, 0., 1.) * 1.3 + o.mm * 0.25 * ss(0.35, 0.7, lie.s)).min(1.) * ss(1.5, 7., o.edge);
            let hollow = chasms.iter().any(|c| hypot(c[0] - fx, c[1] - fz) < 44.);
            lie.hollow = hollow;
            let lie = *lie;
            let column = Column {
                h: o.h,
                a: lie.a,
                inv,
                rough,
                heart: ss(0.25, 0.5, o.mm),
                halls: halls(w, px, pz),
                open: o.edge > 9. && reach(w, &o, fx, fz, o.h) == 1.,
                tight: o.edge < 9. || o.h < SEA + 5.,
                hold: self.hold.get(ci).copied().unwrap_or(-1),
            };
            raw.fill(-5.);
            ext.fill(1);
            let lat = [&self.lat[0][..], &self.lat[1], &self.lat[2], &self.lat[3]];
            terrain::column(n, &lat, &column, chasms.as_flattened(), wx, wz, ny, yg, &mut raw, &mut ext);
            if !isles.is_empty() {
                sky.fill(None);
            }
            for (at, s) in isles.iter().enumerate() {
                if s.column(w, &mut scan, px, pz, true) == 0 {
                    continue;
                }
                for y in s.lo.max(3)..=s.hi.min(top as i32) {
                    let d = s.at(w, &mut scan, px, y as f64 + 0.5, pz, true);
                    let y = y as usize;
                    if d > raw[y] {
                        raw[y] = d;
                        if d > 0. {
                            sky[y] = Some((at, scan.top - y as f64 - 0.5, scan.deep));
                            ext[y] = 0;
                        }
                    }
                }
            }
            let wet = if o.wl < 0. { 0 } else { o.wl.max(o.fall - 0.3).ceil() as usize };
            self.water(ci, k);
            // depth counts the solid blocks since the last air, none yet at the very top
            let (mut depth, mut cv, mut seen) = (99, STONE, false);
            let ns = n.n2(fx * 0.05, fz * 0.05);
            let slab = 54. + ns * 10.;
            for y in (0..=top).rev() {
                let (i, d, fy) = (base + y, raw[y], y as f64);
                if d <= 0. {
                    self.d[i] = byte(d).min(-1) as i8;
                    if ext[y] != 0 && y < wet {
                        self.t[i] = WATER;
                    } else if ext[y] != 0 && fy < SEA {
                        self.t[i] = WATER;
                        if fy == SEA - 1. && ecology::sea_ice(&o, n, px, pz, ecology) {
                            self.t[i] = ICE;
                            self.d[i] = 60;
                        }
                    } else if ext[y] == 0 && y <= 13 && y <= yg {
                        self.t[i] = if n.n2(fx * 0.006 + 40., fz * 0.006) > 0.05 { LAVA } else { WATER };
                    }
                    depth = -1;
                    continue;
                }
                self.d[i] = byte(d).max(1) as i8;
                depth = if depth == 99 { 0 } else { depth + 1 };
                if y < 2 {
                    self.t[i] = BEDROCK;
                    continue;
                }
                let up = clamp((raw[y - 1] - raw[y + 1]) * 0.5, 0., 1.);
                if let (false, Some((at, above, inside))) = (isles.is_empty(), sky[y]) {
                    self.t[i] = isles[at].rock(w, scan.wet, fx, fy, fz, depth, up, above, inside);
                    if depth == 0 && !seen {
                        seen = true;
                        self.pixel(ci, colour, 1.15);
                    }
                    continue;
                }
                let near = o.h - fy < 7. + lie.a * 1.2 && !(hollow && y < 92);
                if depth == 0 {
                    if near {
                        cv = w.cover(&o, up, fy + 0.5, fx, fz);
                    } else {
                        let m = n.n3(fx * 0.045, fy * 0.05, fz * 0.045);
                        cv = if fy < 56. + ns * 10. { SLATE } else { STONE };
                        if up > 0.55 && m > if hollow { -0.05 } else { 0.32 } {
                            cv = MOSS;
                        }
                        if o.wd > 0.4 && y > 86 {
                            cv = REDROCK;
                        }
                        self.wall(i);
                    }
                    self.t[i] = cv;
                    if !seen {
                        seen = true;
                        if fy < SEA - 1. {
                            self.pixel(ci, [58., 150., 178.], 1. - (SEA - fy) * 0.022);
                        } else {
                            let c = if cv == GRASS { colour } else { rules.mat[cv as usize] };
                            self.pixel(ci, c, clamp(1. - (lie.sx + lie.sz) * 0.16, 0.55, 1.3) * (0.74 + fy / 480.));
                        }
                    }
                } else {
                    let steep = |s: f64, m: f64| lie.s > s || o.mm > m;
                    self.t[i] = if ecology && near && depth <= 6 {
                        ecology::layer(&o, lie.s, cv, y as i32, depth, ns)
                    } else if near && depth <= 3 {
                        match cv {
                            GRASS => if lie.s > 0.8 { STONE } else { DIRT },
                            SNOW if depth == 1 => SNOW,
                            SNOW => if steep(0.7, 0.3) { STONE } else { DIRT },
                            _ => cv,
                        }
                    } else if o.wd > 0.4 && y > 86 {
                        REDROCK
                    } else if fy < slab {
                        SLATE
                    } else {
                        STONE
                    };
                    if raw[y - 1] <= 0. && !near {
                        self.wall(i);
                    }
                }
            }
        }
        self.isles = isles;
    }

    fn wall(&mut self, i: usize) {
        if self.walls.len() < 8192 {
            self.walls.push(i);
        }
    }

    fn ores(&mut self, w: &World, mh: f64) {
        let r = &mut Rng((w.n.hash(self.cx, self.cz, 5) * 4294967296.) as i32 as u32);
        let sea = SEA as i32;
        for (n, id, y0, y1, size) in [
            (50, COAL, 44, 380, 1.3),
            (34, COPPER, 32, 260, 1.2),
            (36, IRON, 10, 280, 1.1),
            (15, GOLD, 6, 86, 1.),
            (7, AMBER, 44, 210, 0.9),
            (6, RUBY, 6, 74, 0.9),
            (6, SAPPHIRE, 6, 74, 0.9),
            (7, DIAMOND, 4, 42, 0.9),
            (13, PESO_ORE, 50, 340, 0.9),
            (7, PESO_DEEP, 5, 66, 0.9),
        ] {
            self.vein(r, n, id, y0, y1, size);
        }
        let mid = self.cols[17 + 17 * W];
        if mid.wd > 0.3 {
            self.vein(r, 26, EMBERITE, 60, 250, 1.);
        }
        if mid.t < -0.34 {
            self.vein(r, 34, FROSTSTEEL, sea + 40, 460, 1.);
        }
        if mid.bio == GLADE || self.deep {
            self.vein(r, 26, MOONSILVER, 24, sea + 16, 1.);
        }
        if mh > 330. {
            self.vein(r, 14, STARMETAL, 330, 478, 1.);
        }
        let walls = self.walls.len();
        if walls <= 12 {
            return;
        }
        // extra ore along cave walls, so exploring pays off
        for _ in 0..(6. + walls as f64 * 0.018).min(80.) as i32 {
            let i = self.walls[r.index(walls)];
            let (c, y) = (i / H, i % H);
            let v = r.next();
            let pick = |of: &[(f64, u16)]| of.iter().find(|p| v < p.0).unwrap().1;
            let id = if y < 30 && v < 0.16 {
                NIGHTGLASS
            } else if y < 40 && v > 0.90 {
                EMBERITE
            } else if y < 64 {
                pick(&[(0.2, LUMINITE), (0.4, IRON), (0.52, GOLD), (0.62, RUBY), (0.72, SAPPHIRE), (0.8, DIAMOND), (0.87, COAL), (0.94, PESO_DEEP), (2., AMBER)])
            } else {
                pick(&[(0.34, COAL), (0.58, COPPER), (0.78, IRON), (0.86, PESO_ORE), (0.94, LUMINITE), (2., AMBER)])
            };
            let size = 0.9 + r.next() * 0.5;
            self.ore(r, (c % CS) as i32, y as i32, (c / CS) as i32, id, size);
        }
    }

    fn vein(&mut self, r: &mut Rng, n: i32, id: u16, y0: i32, y1: i32, size: f64) {
        for _ in 0..(n as f64 + r.next()) as i32 {
            let x = r.index(CS) as i32;
            let y = y0 + (r.next() * (y1 - y0) as f64) as i32;
            let z = r.index(CS) as i32;
            let size = size + r.next() * 0.6;
            self.ore(r, x, y, z, id, size);
        }
    }

    fn ore(&mut self, r: &mut Rng, x: i32, y: i32, z: i32, id: u16, size: f64) {
        let a = size.ceil() as i32;
        for dz in -a..=a {
            for dx in -a..=a {
                for dy in -a..=a {
                    let (x, y, z) = (x + dx, y + dy, z + dz);
                    if x < 0 || z < 0 || x >= 32 || z >= 32 || y < 3 || y > H as i32 - 8 || (dx * dx + dy * dy + dz * dz) as f64 > size * size * (0.6 + r.next() * 0.6) {
                        continue;
                    }
                    let i = y as usize + H * (x as usize + CS * z as usize);
                    if matches!(self.t[i], STONE | SLATE | REDROCK | MOSS) {
                        self.t[i] = id;
                    }
                }
            }
        }
    }

    /// Towns, buildings and dungeons on the finished ground: Gen.features.
    pub fn build(&mut self, w: &World, m: &mut Walker) {
        self.folk.clear();
        for p in w.plans_near(m, (self.cx * 32 + 16) as f64, (self.cz * 32 + 16) as f64, 17., true) {
            self.lay(&w.facts, &p);
        }
    }
    /// The column of a place in the world, if it lies in this chunk.
    fn own(&self, x: i32, z: i32) -> Option<usize> {
        let (x, z) = (x - self.cx * 32, z - self.cz * 32);
        ((0..32).contains(&x) && (0..32).contains(&z)).then(|| (x + z * 32) as usize)
    }
    fn lay(&mut self, f: &Facts, p: &Plan) {
        let (x0, z0) = (self.cx * 32, self.cz * 32);
        for ((x, z), &[y, far]) in here(&p.soil, x0, z0) {
            let Some(c) = self.own(x, z) else { continue };
            if p.foot.contains(&(x, z)) {
                continue;
            }
            let b = c * H;
            let mut soil = Soil { f, t: &mut self.t[b..b + H], d: &mut self.d[b..b + H] };
            if let Some(h) = soil.surface(y) {
                soil.bring(y, target(h, y as f64, far as f64 / 100.));
            }
        }
        for ((x, z), &[from, to]) in here(&p.level, x0, z0) {
            let Some(c) = self.own(x, z) else { continue };
            if p.foot.contains(&(x, z)) {
                continue;
            }
            let b = c * H;
            Soil { f, t: &mut self.t[b..b + H], d: &mut self.d[b..b + H] }.bring((from as i32).max(to as i32 - 6), to as f64);
        }
        if matches!(p.about, About::Town(_) | About::Ruin(_)) {
            self.cover(f, p);
        }
        for &(x, z) in &p.flood {
            let Some(c) = self.own(x, z) else { continue };
            let b = c * H;
            let mut y = SEA as usize - 1;
            while y > 2 && self.t[b + y] == AIR {
                self.t[b + y] = WATER;
                self.d[b + y] = self.d[b + y].min(-1);
                y -= 1;
            }
        }
        for ((x, z), &[at, ground, v, up]) in here(&p.paint, x0, z0) {
            let Some(c) = self.own(x, z) else { continue };
            let t = &mut self.t[c * H..(c + 1) * H];
            let mut y = (H as i32 - 4).min(at + 5);
            while y > at - 7 && !f.is(t[y as usize] as i32, K_SMOOTH as i32) {
                y -= 1;
            }
            // where a cave opens below a trail, planks lead across
            if y < at - 2 && matches!(p.about, About::Trail(_)) {
                t[at as usize - 1] = f.sh(P_OAK as i32, S_CUBE as i32) as u16;
                self.d[c * H + at as usize - 1] = -128;
                continue;
            }
            let i = y as usize;
            if y <= at - 7 || t[i] >= 0x8000 {
                continue;
            }
            if ground != 0 {
                t[i] = ground as u16;
                if f.is(t[i - 1] as i32, K_SMOOTH as i32) {
                    t[i - 1] = ground as u16;
                }
            }
            if v != 0 && matches!(f.block(t[i + 1] as i32), K_AIR | K_PLANT) {
                t[i + 1] = v as u16;
                if up != 0 {
                    t[i + 2] = up as u16;
                }
            }
        }
        for &[x, y, z, v, dens] in p.cells_of(self.cx, self.cz) {
            let Some(c) = self.own(x, z) else { continue };
            let i = c * H + y as usize;
            if dens != 0 {
                if dens > self.d[i] as i32 {
                    self.d[i] = dens as i8;
                    if dens > 0 {
                        self.t[i] = v as u16;
                    }
                }
                continue;
            }
            let old = self.t[i] as i32;
            // small things and leaves give way to whatever is there
            if (matches!(f.block(v), K_LEAF | K_PLANT | K_TRUNK) || f.hangs(v)) && !matches!(f.block(old), K_AIR | K_LEAF | K_PLANT) {
                continue;
            }
            if f.smooth(old) {
                self.d[i] = -128;
            }
            self.t[i] = v as u16;
        }
        if let Some(v) = &p.vol {
            self.lay_box(f, v);
        }
        for n in &p.folk {
            if self.own(n[0], n[2]).is_some() {
                self.folk.push(*n);
            }
        }
    }
    /// Closes the ground of a town where a cave opens in it: nobody builds a street over a hole.
    fn cover(&mut self, f: &Facts, p: &Plan) {
        let smooth = |t: &[u16], c: usize, y: i32| f.smooth(t[c * H + y as usize] as i32);
        let mut holes = vec![];
        for ((x, z), &[_, to]) in here(&p.level, self.cx * 32, self.cz * 32) {
            let Some(c) = self.own(x, z) else { continue };
            let crest = (to as f64 - 0.5).floor() as i32;
            if !p.foot.contains(&(x, z)) && crest > 8 && (crest - 4..=crest + 1).all(|y| self.t[c * H + y as usize] == AIR) {
                holes.push((c, crest, to as f64));
            }
        }
        // the skin of the nearest ground that is whole
        let skins: Vec<u16> = holes
            .iter()
            .map(|&(c, crest, _)| {
                let (x, z) = (c as i32 % 32, c as i32 / 32);
                let whole = |i: i32, j: i32| {
                    let q = (i + 32 * j) as usize;
                    (-2..=2).map(|k| crest + k).find(|&y| smooth(&self.t, q, y) && self.t[q * H + y as usize + 1] == AIR).map(|y| self.t[q * H + y as usize])
                };
                let near = (1..12).find_map(|r| (-r..=r).flat_map(|i| (-r..=r).map(move |j| (i, j))).filter(|&(i, j)| i32::max(i32::abs(i), i32::abs(j)) == r && (0..32).contains(&(x + i)) && (0..32).contains(&(z + j))).find_map(|(i, j)| whole(x + i, z + j)));
                near.unwrap_or(STONE)
            })
            .collect();
        for ((c, crest, h), skin) in holes.into_iter().zip(skins) {
            for y in crest - 4..=crest + 1 {
                let i = c * H + y as usize;
                let d = round(clamp(h - y as f64 - 0.5, -1., 1.) * 110.) as i8;
                self.d[i] = if y <= crest { d.max(1) } else { d.min(-1) };
                if y <= crest {
                    self.t[i] = if y == crest { skin } else { STONE };
                }
            }
        }
    }
    fn lay_box(&mut self, f: &Facts, v: &Vol) {
        let (x0, z0) = (self.cx * 32, self.cz * 32);
        let h = v.h as usize;
        for z in v.z0.max(z0)..(v.z0 + v.d).min(z0 + 32) {
            for x in v.x0.max(x0)..(v.x0 + v.w).min(x0 + 32) {
                let a = h * (x - v.x0 + v.w * (z - v.z0)) as usize;
                let b = v.y0 as usize + H * (x - x0 + 32 * (z - z0)) as usize;
                for y in 0..h {
                    let id = v.v[a + y] as i32;
                    if id == NONE {
                        continue;
                    }
                    if v.r[a + y] != 0 {
                        self.d[b + y] = v.r[a + y];
                    } else if f.smooth(self.t[b + y] as i32) {
                        self.d[b + y] = -128;
                    }
                    self.t[b + y] = id as u16;
                }
            }
        }
    }

    /// Everything that grows, on the finished ground and around the buildings.
    pub fn grow(&mut self, w: &World, m: &mut Walker) {
        let mut trees: Vec<Tree> = Vec::new();
        for dz in -1..=2 {
            for dx in -1..=2 {
                trees.extend(w.trees_for(m, (self.cx * 2 + dx, self.cz * 2 + dz)).iter());
            }
        }
        let shade = if w.style.ecology { self.shade(&trees) } else { Vec::new() };
        self.plants(w, &shade);
        let (x0, z0) = (self.cx * 32, self.cz * 32);
        for t in &trees {
            if !w.style.ecology || t.x + t.reach >= x0 && t.x - t.reach < x0 + 32 && t.z + t.reach >= z0 && t.z - t.reach < z0 + 32 {
                t.grow(self);
            }
        }
        let isles = std::mem::take(&mut self.isles);
        let mut scan = Scan::default();
        for s in &isles {
            self.brook(w, s, &mut scan);
            s.dress(w, &mut scan, x0, z0, self);
        }
        self.isles = isles;
        if let Some(c) = self.star {
            c.dress(w, self);
        }
        self.close();
    }

    fn shade(&self, trees: &[Tree]) -> Vec<f32> {
        let mut shade = vec![0f32; COLS];
        for t in trees.iter().filter(|t| t.crown > 0.) {
            let (x, z, r) = (t.x - self.cx * 32, t.z - self.cz * 32, (t.crown + 1.).ceil() as i32);
            let scale = 1. / ((t.crown + 1.) * (t.crown + 1.));
            for b in (z - r).max(0)..=(z + r).min(31) {
                for a in (x - r).max(0)..=(x + r).min(31) {
                    let cover = (1. - ((a - x) * (a - x) + (b - z) * (b - z)) as f64 * scale) as f32;
                    let s = &mut shade[(a + b * 32) as usize];
                    *s = s.max(cover);
                }
            }
        }
        shade
    }

    fn plants(&mut self, w: &World, shade: &[f32]) {
        let (n, ecology) = (&w.n, w.style.ecology);
        for ci in 0..COLS {
            let (x, z) = (ci % CS, ci / CS);
            let (o, lie) = (self.cols[col(x, z)], self.lie[col(x, z)]);
            let (wx, wz) = (self.cx * 32 + x as i32, self.cz * 32 + z as i32);
            let (fx, fz) = (wx as f64, wz as f64);
            for y in (4..=self.top.min(H - 8)).rev() {
                let i = ci * H + y;
                let t = self.t[i];
                if self.kind(i) != K_SMOOTH || t & PLACED != 0 {
                    continue;
                }
                let (yi, fy) = (y as i32, y as f64);
                let isle = fy > o.h + lie.a + 12.;
                if self.t[i + 1] == AIR && fy >= SEA - 1. {
                    if ecology {
                        if (isle || (o.h - fy).abs() < 3. + lie.a && lie.s < 0.91 && o.scar < 0.3) && self.t[i + 2] == AIR {
                            let patch = n.n2(fx * 0.069 + 20., fz * 0.069) + 0.32 * o.patch;
                            self.t[i + 1] = ecology::ground(&o, t, shade[ci] as f64, patch, n.hash(wx, wz, 41 + yi), n.hash(wx, wz, 47 + yi), isle);
                        }
                    } else if t == GRASS {
                        let p = meadow(w, &o, wx, wz, yi, isle);
                        if p != AIR {
                            self.t[i + 1] = p;
                        }
                    } else if (t == SAND || t == REDROCK) && fy > SEA {
                        if n.hash(wx, wz, 43) < if o.bio == BADLANDS { 0.02 } else { 0.008 } {
                            self.t[i + 1] = DEADBUSH;
                        }
                    } else if t == SAND && fy >= SEA - 1. && o.t < 0.5 && n.hash(wx, wz, 44) < 0.03 {
                        self.t[i + 1] = REED;
                    }
                }
                let flow = o.fx * o.fx + o.fz * o.fz;
                if (!ecology || o.foam < 0.04 && o.fall == 0. && flow < 0.12)
                    && self.t[i + 1] == WATER
                    && self.t[i + 2] == AIR
                    && (fy >= SEA - 4. && fy < SEA && o.edge > 3. || o.wl > 0. && flow < 0.3 && o.wl > fy + 1.)
                    && o.land > 0.98
                    && o.t > -0.3
                    && n.hash(wx, wz, 45) < if o.bio == MARSH { 0.16 } else { 0.06 }
                {
                    self.t[i + 2] = LILY;
                }
                if w.style.tides && (o.h - fy).abs() < 3. + lie.a && !isle {
                    if self.t[i + 1] == WATER {
                        self.weed(w, &o, i, x, z, yi);
                    } else if fy >= SEA - 1. && matches!(self.t[i + 1], AIR | TALLGRASS | FERN | FL_RED..=FL_WHITE) && self.t[i + 2] == AIR {
                        self.spray(w, i, wx, wz, yi, t);
                    }
                }
                if o.h - fy <= 7. + lie.a {
                    continue;
                }
                if ecology {
                    if matches!(t, STONE | SLATE | MOSS | REDROCK) {
                        ecology::cavern(&mut self.t, i, yi, lie.hollow && y < 55, n, wx, wz);
                    }
                    continue;
                }
                let deep = self.deep && y < 44;
                if self.t[i + 1] == AIR && self.t[i + 2] == AIR {
                    let r = n.hash(wx.wrapping_mul(3).wrapping_add(yi), wz, 51);
                    let m = n.n3(fx * 0.05, fy * 0.05, fz * 0.05);
                    let rare = if deep {
                        0.07
                    } else if m > 0.15 {
                        0.035
                    } else {
                        0.006
                    };
                    if deep && r < 0.012 && self.t[i + 4] == AIR && self.t[i + 5] == AIR {
                        self.t[i + 1] = BIGGLOW;
                    } else if r < rare {
                        self.t[i + 1] = GLOWCAP;
                    } else if r > 0.965 {
                        self.t[i + 1] = STALAG;
                    } else if deep && r > 0.93 {
                        self.t[i + 1] = FERN;
                    }
                }
                if self.t[i - 1] == AIR && self.t[i - 2] == AIR && n.hash(wx, wz.wrapping_mul(3).wrapping_add(yi), 52) < 0.035 {
                    self.t[i - 1] = STALAC;
                }
            }
        }
    }

    /// A plant on the bed of open water, away from everything that was built.
    fn weed(&mut self, w: &World, o: &Col, i: usize, x: usize, z: usize, y: i32) {
        let cells = (1..64).find(|k| self.t[i + k] & 255 != WATER).unwrap_or(0);
        if cells < 2 || !matches!(self.t[i + cells], AIR | LILY | ICE) || !(waters::BED..=waters::LAST).contains(&self.t[i]) {
            return;
        }
        let (wx, wz) = (self.cx * 32 + x as i32, self.cz * 32 + z as i32);
        let v = waters::weed(o, &w.n, self.t[i], wx, y as f64 + 0.5, wz, cells as i32 - 1);
        if v == 0 {
            return;
        }
        for dz in -2isize..=2 {
            for dx in -2isize..=2 {
                let (a, b) = (x as isize + dx, z as isize + dz);
                if a < 0 || b < 0 || a > 31 || b > 31 {
                    continue;
                }
                let c = (a as usize + CS * b as usize) * H + y as usize;
                if (0..cells + 2).any(|k| self.t[c + k] & PLACED != 0 || matches!(self.kind(c + k), K_CUBE | K_FIX)) {
                    return;
                }
            }
        }
        self.t[i + 1] = WATER | v << 8;
    }

    /// Ferns and mosses on the ledges that a fall keeps damp.
    fn spray(&mut self, w: &World, i: usize, x: i32, z: i32, y: i32, soil: u16) {
        let rock = matches!(soil, STONE | SLATE | REDROCK | waters::GRANITE);
        if !rock && !matches!(soil, MOSS | GRASS | DIRT | CLAY | SAND) {
            return;
        }
        let (fx, fy, fz) = (x as f64 + 0.5, y as f64 + 1., z as f64 + 0.5);
        let mut near = 0f64;
        for f in &self.falls {
            let [lx, lz, dx, dz, wide, up, lo, _] = f.map(f64::from);
            if fy > up + 2. || fy < lo - 1. || up - lo < 1.5 {
                continue;
            }
            // distance to the sheet, which stands across the stream
            let (qx, qz) = (fx - lx, fz - lz);
            let (along, across) = (qx * dx + qz * dz, (qz * dx - qx * dz).abs() - wide);
            let d = hypot(along - 1., across.max(0.));
            if d < 1.3 {
                return; // nothing keeps its roots under the falling water
            }
            near = near.max(1. - d / (3.5 + (up - lo).min(14.) * 0.35));
        }
        if near > 0. {
            let v = waters::spray(&w.n, x, z, near, rock);
            if v != 0 {
                self.t[i + 1] = v;
            }
        }
    }

    /// Water of the brook on an isle.
    fn brook(&mut self, w: &World, s: &Isle, scan: &mut Scan) {
        for ci in 0..COLS {
            let (px, pz) = ((self.cx * 32) as f64 + (ci % CS) as f64 + 0.5, (self.cz * 32) as f64 + (ci / CS) as f64 + 0.5);
            let Some([level, fx, fz, foam]) = s.stream(w, scan, px, pz) else { continue };
            let (b, top) = (ci * H, level.ceil() as usize - 1);
            let mut y = top;
            while y > top - 4 && self.kind(b + y) != K_SMOOTH {
                y -= 1;
            }
            if y == top || y == top - 4 {
                continue;
            }
            self.t[b + y + 1..=b + top].fill(WATER);
            self.d[b + y + 1..=b + top].fill(-128);
            for q in b + top + 1..b + top + 3 {
                if self.kind(q) == K_PLANT {
                    self.t[q] = AIR;
                }
            }
            self.level[ci] = round(level * 64.) as i16;
            self.flow[0][ci] = fx as i32 as i8;
            self.flow[1][ci] = fz as i32 as i8;
            self.foam[ci] = foam as i32 as u8;
        }
    }

    /// Structures and caves may have opened a bank: whole blocks close it again, or water would stand there with a bare side.
    fn close(&mut self) {
        if self.hold.is_empty() {
            return;
        }
        for ci in 0..COLS {
            if self.level[ci] != 0 {
                continue;
            }
            let b = ci * H;
            for q in AROUND {
                let n = &self.cols[beside(col(ci % CS, ci / CS), q)];
                if n.wl < SEA || n.fall != 0. {
                    continue;
                }
                let y = n.wl.ceil() as usize - 1;
                let mut low = y;
                while low > 3 && low > y - 6 && self.kind(b + low) == K_AIR {
                    low -= 1;
                }
                if low == y {
                    continue;
                }
                let m = self.t[b + low];
                let id = if m == GRASS {
                    DIRT
                } else if self.kind(b + low) == K_SMOOTH && m & PLACED == 0 {
                    m
                } else {
                    STONE
                };
                self.t[b + low + 1..=b + y].fill(id);
                self.d[b + low + 1..=b + y].fill(127);
            }
        }
    }

    fn index(&self, x: i32, y: i32, z: i32, low: i32) -> Option<usize> {
        let (x, z) = (x - self.cx * 32, z - self.cz * 32);
        (x >= 0 && z >= 0 && x < 32 && z < 32 && y >= low && y < H as i32 - 2).then(|| y as usize + H * (x as usize + CS * z as usize))
    }
}

/// Trees and rocks give way to what stands there already.
impl Put for Chunk {
    fn put(&mut self, x: i32, y: i32, z: i32, v: u16) {
        let Some(i) = self.index(x, y, z, 1) else { return };
        let k = self.kind(i);
        if k == K_AIR || k == K_PLANT || k == K_LEAF && self.kind[(v & 255) as usize] != K_LEAF {
            self.t[i] = v;
        }
    }

    fn dens(&mut self, x: i32, y: i32, z: i32, v: u16, d: f64) {
        let Some(i) = self.index(x, y, z, 3) else { return };
        let (k, q) = (self.kind(i), byte(d));
        if k == K_AIR || k == K_PLANT || k == K_LEAF {
            if d > 0. {
                self.t[i] = v;
                self.d[i] = q.max(1) as i8;
            } else if k != K_LEAF && q > self.d[i] as i32 {
                self.d[i] = q.min(-1) as i8;
            }
        } else if k == K_SMOOTH && self.t[i] & PLACED == 0 && d > 0. {
            if matches!(self.t[i], GRASS | SNOW | DIRT | SAND) {
                self.t[i] = v;
            }
            if q > self.d[i] as i32 {
                self.d[i] = q as i8;
            }
        }
    }
}

/// What grows on the grass of the first worlds.
fn meadow(w: &World, o: &Col, wx: i32, wz: i32, y: i32, isle: bool) -> u16 {
    let n = &w.n;
    let (x, z) = (wx as f64, wz as f64);
    let mut r = n.hash(wx, wz, 41 + y);
    let fl = n.n2(x * 0.035 + 20., z * 0.035);
    let k = n.n2(x * 0.02 + 70., z * 0.02 - 9.);
    let pick = n.hash(wx, wz, 47 + y);
    let b = if isle { 0 } else { o.surface_bio };
    let grass = match b {
        5 => 0.20,
        6 => 0.16,
        MARSH => 0.22,
        MOOR | FIELDS => 0.06,
        _ => 0.085,
    };
    let either = |yes: bool, a: f64, b: f64| if yes { a } else { b };
    let bloom = match b {
        _ if isle => 0.16,
        FIELDS => either(fl > -0.30, 0.27, 0.06),
        MOOR => either(fl > -0.12, 0.34, 0.05),
        0 | 3 => either(fl > 0.16, 0.20, 0.012),
        7 | BADLANDS => 0.008,
        _ => either(fl > 0.24, 0.13, 0.008),
    };
    let fern = match b {
        ELDER => 0.17,
        6 | MARSH => 0.10,
        1 | 8 | GLADE => 0.055,
        _ => 0.,
    };
    if r < grass {
        return TALLGRASS;
    }
    r -= grass;
    if r < bloom {
        return if b == MOOR {
            if pick < 0.9 { HEATHER } else { FL_WHITE }
        } else if b == FIELDS && k > 0.22 {
            HEATHER
        } else if b == 2 {
            if pick < 0.8 { FL_RED } else { FL_YELLOW }
        } else if pick < 0.14 {
            FL_WHITE
        } else if k > 0.3 {
            FL_BLUE
        } else if k > 0. {
            FL_YELLOW
        } else if k > -0.3 {
            FL_WHITE
        } else {
            FL_RED
        };
    }
    r -= bloom;
    if r < fern {
        return FERN;
    }
    r -= fern;
    if r < 0.006 {
        return BERRY;
    }
    r -= 0.006;
    let glade = b == GLADE;
    let mushroom = match b {
        GLADE => 0.05,
        1 | 2 | 8 | ELDER => 0.010,
        _ => 0.,
    };
    let moonbloom = if glade {
        0.09
    } else if isle || b == 3 {
        0.018
    } else if b == ELDER {
        0.014
    } else {
        0.
    };
    if r < mushroom {
        MUSHROOM
    } else if r < moonbloom {
        MOONBLOOM
    } else if r < either(glade, 0.13, 0.) {
        GLOWCAP
    } else if (o.h < SEA + 1.4 || o.edge < 2.2 && o.wl < 0.) && r < either(b == MARSH, 0.42, 0.30) {
        REED
    } else {
        AIR
    }
}

/// What a map of columns has for one chunk, without looking at everything when there is a lot.
fn here<T>(l: &std::collections::HashMap<(i32, i32), T>, x0: i32, z0: i32) -> impl Iterator<Item = ((i32, i32), &T)> {
    let few = l.len() < COLS;
    let all = few.then(|| l.iter().map(|(&k, v)| (k, v))).into_iter().flatten();
    all.chain((0..if few { 0 } else { 32 }).flat_map(move |i| (0..32).filter_map(move |j| l.get(&(x0 + i, z0 + j)).map(|v| ((x0 + i, z0 + j), v)))))
}
