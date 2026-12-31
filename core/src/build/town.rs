//! A whole town, planned around its square: streets that follow the ground, houses with their doors to the street, fields, walls
//! and everybody who lives there. Town.java does the same: change both.
use super::facts::{at, sh};
use super::houses::{self, House, Houses};
use super::ids::*;
use super::plan::{About, Gen, Plan};
use super::sites::{LARGE, Site};
use super::ward::Ward;
use crate::cover::{BADLANDS, MARSH};
use crate::exact::{atan2, cos, hypot, sin};
use crate::java_random::Random;
use crate::world::Cell;
use std::collections::HashMap;
use std::f64::consts::PI;

pub type Point = [f64; 2];

/// A building in its place: Town.Lot.
#[derive(Clone)]
pub struct Lot {
    pub p: House,
    /// 1 to 5 when lizard folk live here.
    pub scaly: i32,
    pub at: [i32; 3],
    /// Smallest x, smallest z, largest x, largest z.
    pub area: [i32; 4],
}

/// What the game knows about a town besides its blocks.
pub struct Town {
    pub site: Site,
    /// Height of the square.
    pub y: i32,
    pub lair: f64,
    pub lots: Vec<Lot>,
    /// Good places to stand and talk.
    pub spots: Vec<[f64; 3]>,
    /// Where chimneys smoke.
    pub smoke: Vec<[f64; 3]>,
    pub mixed: bool,
    pub ward: Option<Ward>,
    /// Only in the worlds of realm/.
    pub realm: Option<Realm>,
}

/// What the game knows about a settlement of realm/: finished buildings, its quarters and its sights.
#[derive(Clone, Default)]
pub struct Realm {
    pub buildings: i32,
    pub rooms: i32,
    /// Number of its name, x, z.
    pub quarters: Vec<[i32; 3]>,
    /// Kind (Civic), x, y, z.
    pub sights: Vec<[i32; 4]>,
}

impl Town {
    /// In the order in which Town.java reads them.
    pub fn numbers(&self, o: &mut Vec<f64>) {
        fn list<const N: usize>(o: &mut Vec<f64>, l: &[[i32; N]]) {
            o.push(l.len() as f64);
            o.extend(l.as_flattened().iter().map(|&v| f64::from(v)));
        }
        fn places(o: &mut Vec<f64>, l: &[[f64; 3]]) {
            o.push(l.len() as f64);
            o.extend(l.as_flattened());
        }
        o.extend([self.y as f64, self.lair, f64::from(self.mixed), self.lots.len() as f64]);
        for l in &self.lots {
            o.extend([l.p.job as i32, l.scaly].map(f64::from));
            o.extend(l.at.map(f64::from));
            o.extend(l.area.map(f64::from));
            list(o, &l.p.beds);
        }
        places(o, &self.spots);
        places(o, &self.smoke);
        o.push(self.ward.as_ref().map_or(-1., |w| w.level as f64));
        if let Some(w) = &self.ward {
            o.push(w.gates.len() as f64);
            for g in &w.gates {
                o.extend([g.at[0], g.at[1], g.at[2], g.side as i32].map(f64::from));
                list(o, &g.bars);
            }
            places(o, &w.ring);
        }
        if let Some(r) = &self.realm {
            o.extend([r.buildings, r.rooms].map(f64::from));
            list(o, &r.quarters);
            list(o, &r.sights);
        }
    }
}

/// A town while it is planned.
pub struct Draft<'a, 'g> {
    pub g: &'g mut Gen<'a>,
    /// Houses and town draw from the same random numbers.
    pub draw: Houses<'a>,
    pub p: Plan,
    pub t: Town,
    pub plaza: i32,
    pub road: Vec<Point>,
    /// Along every street: x, z and its direction.
    pub streets: Vec<Vec<[f64; 4]>>,
    pub fields: Vec<[i32; 4]>,
    pub land: HashMap<Cell, [f64; 2]>,
    pub field_work: Vec<[i32; 4]>,
    /// The points of the road by squares of 16 m, for quick questions.
    pub road_at: HashMap<Cell, Vec<Point>>,
    pub paths: Vec<Point>,
    /// The roads that lead out through the gates.
    pub gateways: Vec<Point>,
}

const CROP: [i32; 6] = [prop::WHEAT, prop::WHEAT, prop::CABBAGE, prop::PUMPKIN, prop::CARROT, prop::GRAPES];

/// All trades of a kind in random order: Job.of.
fn trades(kind: i32, r: &mut Random) -> Vec<Job> {
    let mut l: Vec<Job> = Job::ALL.into_iter().filter(|j| j.kind() == kind).collect();
    r.shuffle(&mut l);
    l
}
fn floor(v: f64) -> i32 {
    v.floor() as i32
}
/// The quarter turn that lets a door look back along a direction.
pub fn facing(nx: f64, nz: f64) -> i32 {
    if nx.abs() > nz.abs() {
        if nx > 0. { 1 } else { 3 }
    } else if nz > 0. {
        2
    } else {
        0
    }
}

impl Gen<'_> {
    /// Kind 0.
    pub fn town(&mut self, k: Cell) -> Option<Plan> {
        let s = (*self.w.site(self.m, k)?).clone();
        let look = match s.seed.rem_euclid(3) {
            1 if s.size == LARGE => "gothic",
            2 if s.size == LARGE => "bright",
            _ => "town",
        };
        let den = self.w.den(self.m, 0, (s.x.div_euclid(self.w.spacing()), s.z.div_euclid(self.w.spacing())));
        let lair = den.map_or(s.lair, |d| atan2((d.z - s.z) as f64, (d.x - s.x) as f64));
        let w = self.w;
        let mut d = Draft {
            draw: Houses::new(&w.facts, s.style, Random::new(s.seed as i64), s.colors[0], s.colors[1]),
            p: Plan::new([s.x, s.y, s.z], look),
            plaza: 10 + s.size,
            t: Town { y: s.y, site: s, lair, lots: vec![], spots: vec![], smoke: vec![], mixed: false, ward: None, realm: None },
            road: vec![],
            streets: vec![],
            fields: vec![],
            land: HashMap::new(),
            field_work: vec![],
            road_at: HashMap::new(),
            paths: vec![],
            gateways: vec![],
            g: self,
        };
        d.make();
        let Draft { mut p, t, .. } = d;
        p.about = About::Town(t);
        Some(p)
    }
}

impl Draft<'_, '_> {
    fn make(&mut self) {
        let s = self.t.site.clone();
        let n = &self.g.w.n;
        let (x, z) = (s.x as f64 + 0.5, s.z as f64 + 0.5);
        let danger = n.hash(s.x, s.z, 709) * 7. % 1.;
        let more = if danger < if matches!(s.bio, 7 | 8 | BADLANDS | MARSH) { 0.6 } else { 0.4 } {
            1
        } else if danger > 0.85 && s.size == 1 {
            -1
        } else {
            0
        };
        let level = (s.size + more).clamp(0, 2);
        let kind = if s.style == houses::BLOSSOM { self.draw.r.index(3) + 2 } else { self.draw.r.index(5) };
        let mid = self.draw.centre(kind);
        let hall = self.square(mid);
        let streets = if s.size == LARGE { 6 } else { 3 + i32::from(s.size > 0) + i32::from(s.size > 1 && self.draw.r.yes()) };
        for i in 0..streets {
            let a = hall + 6.2832 * (i + 1) as f64 / (streets + 1) as f64 + (self.draw.r.next() - 0.5) * 0.35;
            let len = if s.size == LARGE { 122 + self.draw.r.index(12) } else { 36 + s.size * 17 + self.draw.r.index(8) };
            self.street(x, z, a, (self.plaza - 1) as f64, len as f64);
        }
        if s.size == LARGE {
            self.ring(56.);
            self.ring(102.);
            for _ in 0..12 {
                self.branch();
            }
        } else if s.size > 0 {
            for _ in 0..s.size * 2 + 1 {
                self.branch();
            }
        }
        self.stalls();
        for j in self.people() {
            self.settle(j);
        }
        self.staff();
        let farms: Vec<[i32; 4]> = self.t.lots.iter().filter(|l| l.p.job == Job::Farmer && !l.p.beds.is_empty()).map(|l| l.area).collect();
        for a in farms {
            let n = 2 + self.draw.r.index(2);
            self.farm(a, n);
        }
        if s.size >= 2 {
            self.manor();
        }
        self.share();
        let main = streets.min(self.streets.len() as i32) as usize;
        let mut ways = self.road.clone();
        ways.extend(self.t.lots.iter().map(|l| [l.at[0] as f64 + 0.5, l.at[2] as f64 + 0.5]));
        let mut ward = Ward::new(&s, level);
        if ward.plan(self, main, &ways) {
            for q in ward.gatehouses(self) {
                self.gateway(q);
            }
            ward.build(self);
            self.t.ward = Some(ward);
        }
        self.lamps();
        for i in 0..self.t.lots.len() {
            let l = &self.t.lots[i];
            let [x, y, z] = l.at;
            self.g.stamp(&mut self.p, &l.p.b, x, y, z, 0);
            self.t.smoke.extend(l.p.smoke.iter().map(|q| [(x + q[0]) as f64 + 0.5, (y + q[1]) as f64 + 0.8, (z + q[2]) as f64 + 0.5]));
        }
        self.paint();
        self.residents();
        self.clear();
    }
    /// A road from the gate to the nearest street.
    pub fn gateway(&mut self, q: [f64; 4]) {
        let s = &self.t.site;
        let len = hypot(q[2] - q[0], q[3] - q[1]);
        let mut d = 0.;
        while d <= len {
            self.gateways.push([q[0] + (q[2] - q[0]) * d / len, q[1] + (q[3] - q[1]) * d / len]);
            d += 1.4;
        }
        let to = nearest(&self.road, q[0], q[1], 0.).unwrap_or([s.x as f64 + 0.5, s.z as f64 + 0.5]);
        let inside = hypot(to[0] - q[0], to[1] - q[1]);
        let mut d = 0.;
        while d < inside {
            self.gateways.push([q[0] + (to[0] - q[0]) * d / inside, q[1] + (to[1] - q[1]) * d / inside]);
            d += 1.4;
        }
    }
    /// Height of the ground and distance to the water's edge.
    pub fn at(&mut self, x: i32, z: i32) -> [f64; 2] {
        let g = &mut *self.g;
        *self.land.entry((x, z)).or_insert_with(|| {
            let c = g.column(x as f64 + 0.5, z as f64 + 0.5);
            [c.h, c.edge]
        })
    }
    pub fn h(&mut self, x: f64, z: f64) -> f64 {
        self.at(floor(x), floor(z))[0]
    }
    pub fn floor(&mut self, x: f64, z: f64) -> i32 {
        floor(self.h(x, z) - 0.5) + 1
    }
    /// The trades of this town, most needed first.
    fn people(&mut self) -> Vec<Job> {
        let (size, style) = (self.t.site.size, self.t.site.style);
        let r = &mut self.draw.r;
        let mut l = vec![Job::Smith, Job::Enchanter, Job::Farmer];
        if size > 0 {
            l.insert(2, Job::Innkeeper);
        }
        if style == houses::FEN && r.yes() {
            l.push(Job::Fisher);
        }
        if style == houses::HILL && r.yes() {
            l.push(Job::Miner);
        }
        l.insert(1, Job::Guard);
        if self.g.w.style.wilds && !self.t.lots.iter().any(|q| q.p.job == Job::Merchant) {
            l.insert(0, Job::Merchant); // no room for the stall by the square
        }
        let useful = trades(1, r);
        let pretty = trades(2, r);
        let (mut a, mut b, mut homes) = (2 + size * 3, 1 + size * 2, 2 + size * 4);
        let (mut useful, mut pretty) = (useful.into_iter(), pretty.into_iter());
        while a + b + homes > 0 {
            let q = r.index(a + b + homes);
            if q < a {
                a -= 1;
                l.extend(useful.next().filter(|j| !l.contains(j)));
            } else if q < a + b {
                b -= 1;
                l.extend(pretty.next());
            } else {
                l.push(Job::Villager);
                homes -= 1;
            }
        }
        if size > 0 && r.yes() {
            l.push(Job::Farmer);
        }
        if size == LARGE {
            // every trade there is, the busy ones more than once, and streets of homes
            for kind in 1..=2 {
                for j in trades(kind, r) {
                    if !l.contains(&j) {
                        l.push(j);
                    }
                }
            }
            use Job::*;
            l.extend([Innkeeper, Smith, Guard, Baker, Tailor, Guard, Carpenter, Mason, Innkeeper, Herbalist, Guard, Farmer, Farmer]);
            let families = 42 + r.index(14);
            for _ in 0..families {
                let n = l.len();
                l.insert(n.min(12 + r.index(n as i32) as usize), Villager);
            }
        }
        l
    }
    /// Is something built here, or a street this close?
    pub fn overlaps(&self, x0: i32, z0: i32, x1: i32, z1: i32, street: f64) -> bool {
        if self.t.lots.iter().any(|l| x0 <= l.area[2] && x1 >= l.area[0] && z0 <= l.area[3] && z1 >= l.area[1]) || self.fields.iter().any(|q| x0 <= q[2] + 1 && x1 >= q[0] - 1 && z0 <= q[3] + 1 && z1 >= q[1] - 1) {
            return true;
        }
        let m = street.ceil() as i32;
        for i in x0 - m >> 4..=x1 + 1 + m >> 4 {
            for k in z0 - m >> 4..=z1 + 1 + m >> 4 {
                for p in self.road_at.get(&(i, k)).into_iter().flatten() {
                    let dx = (x0 as f64 - p[0]).max(p[0] - x1 as f64 - 1.).max(0.);
                    let dz = (z0 as f64 - p[1]).max(p[1] - z1 as f64 - 1.).max(0.);
                    if dx * dx + dz * dz < street * street {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn pave(&mut self, l: Vec<[f64; 4]>) {
        if l.len() <= 5 {
            return;
        }
        for p in &l {
            let q = [p[0], p[1]];
            self.road.push(q);
            self.road_at.entry((floor(q[0]) >> 4, floor(q[1]) >> 4)).or_default().push(q);
        }
        self.streets.push(l);
    }
    /// Puts a building down when the ground allows it: dry, not too uneven, nothing in the way.
    pub fn fit(&mut self, p: &House, x: i32, z: i32, relief: f64, street: f64) -> Option<Lot> {
        let [x0, z0, x1, z1] = [x + p.x0 - 1, z + p.z0 - 1, x + p.x1 + 1, z + p.z1 + 1];
        if self.overlaps(x0, z0, x1, z1, street) {
            return None;
        }
        let (mut lo, mut hi, mut sum): (f64, f64, f64) = (1e9, -1e9, 0.);
        for i in 0..=4 {
            for k in 0..=4 {
                let q = self.at(x0 + (x1 - x0) * i / 4, z0 + (z1 - z0) * k / 4);
                if q[0] < SEA as f64 + 1.2 || q[1] < 5. {
                    return None;
                }
                (lo, hi) = (lo.min(q[0]), hi.max(q[0]));
                sum += q[0];
            }
        }
        if hi - lo > relief {
            return None;
        }
        let want = self.h(x as f64, z as f64) * 0.55 + sum / 25. * 0.45;
        let mut y = floor(want - 0.5) + 1;
        if hi > y as f64 + 2.6 {
            y = (hi - 2.6).ceil() as i32;
        }
        Some(Lot { p: p.clone(), scaly: 0, at: [x, y, z], area: [x0, z0, x1, z1] })
    }
    /// Lays out the square and puts the main hall on its best side. Returns the direction of the hall.
    fn square(&mut self, mid: House) -> f64 {
        let (x, z) = (self.t.site.x, self.t.site.z);
        let mut s = 0.;
        for i in 0..9 {
            s += self.h((x + (i % 3 - 1) * 4) as f64, (z + (i / 3 - 1) * 4) as f64) / 9.;
        }
        let y = floor(s - 0.5) + 1;
        self.t.y = y - 1;
        self.t.lots.push(Lot { p: mid, scaly: 0, at: [x, y, z], area: [x - 5, z - 5, x + 5, z + 5] });
        let hall = self.draw.build(Job::Elder);
        let (mut best, mut bs, mut side) = (None, 1e9, 0);
        for t in 0..4 {
            let turned = hall.turned(&self.g.w.facts, t);
            let dx = [0, 1, 0, -1][t as usize];
            let dz = [-1, 0, 1, 0][t as usize];
            for o in [-4, 0, 4] {
                for far in [0, 4, 8] {
                    let d = self.plaza + 3 + far;
                    let Some(l) = self.fit(&turned, x + dx * d + if dx == 0 { o } else { 0 }, z + dz * d + if dz == 0 { o } else { 0 }, 99., 0.) else { continue };
                    let (mut lo, mut hi): (f64, f64) = (1e9, -1e9);
                    let a = l.area;
                    for i in 0..9 {
                        let q = self.h(a[0] as f64 + ((a[2] - a[0]) * (i % 3)) as f64 / 2., a[1] as f64 + ((a[3] - a[1]) * (i / 3)) as f64 / 2.);
                        (lo, hi) = (lo.min(q), hi.max(q));
                    }
                    let q = hi - lo + (l.at[1] - y).abs() as f64 * 0.4 + far as f64 * 0.12 + (o as f64).abs() * 0.05;
                    if q < bs {
                        (bs, best, side) = (q, Some(l), t as usize);
                    }
                }
            }
        }
        if let Some(b) = best {
            self.walk(x as f64 + 0.5, z as f64 + 0.5, b.at[0] as f64 + 0.5, b.at[2] as f64 + 0.5);
            self.t.lots.push(b);
        }
        [-1.5708, 0., 1.5708, 3.1416][side]
    }
    /// A street winds away from a point, following ground that is easy to walk.
    fn street(&mut self, mut x: f64, mut z: f64, a: f64, from: f64, len: f64) {
        let mut l = Vec::new();
        let mut dir = a;
        x += cos(a) * from;
        z += sin(a) * from;
        let mut d = 0.;
        while d < len {
            l.push([x, z, cos(dir), sin(dir)]);
            let y = self.h(x, z);
            let (mut bs, mut bd) = (1e9, dir);
            for k in -3..=3 {
                let q = dir + k as f64 * 0.10;
                let (xx, zz) = (x + cos(q) * 6., z + sin(q) * 6.);
                let w = self.at(floor(xx), floor(zz));
                let bad = if w[0] < SEA as f64 + 1.4 || w[1] < 3. { 50. } else { 0. };
                let mut s = (w[0] - y).abs() * 0.6 + (k as f64).abs() * 0.05 + (q - a).abs() * 0.30 + bad + self.draw.r.next() * 0.12;
                for o in &self.t.lots {
                    if within(&o.area, xx, zz, 3.) {
                        s += 20.;
                    }
                }
                if s < bs {
                    (bs, bd) = (s, q);
                }
            }
            if bs > 12. || (self.h(x + cos(bd) * 2., z + sin(bd) * 2.) - y).abs() > 2.2 {
                break;
            }
            dir = bd;
            x += cos(dir) * 2.;
            z += sin(dir) * 2.;
            d += 2.;
        }
        self.pave(l);
    }
    /// A road around the middle that ties the main streets together. It leaves out what is wet, steep or built on.
    fn ring(&mut self, radius: f64) {
        let mut l: Vec<[f64; 4]> = Vec::new();
        let wob = self.draw.r.next() * 6.28;
        let mut y0 = -1.;
        let n = (radius * 2. * PI / 2.) as i32;
        for i in 0..=n {
            let a = (i * 2) as f64 * PI / n as f64;
            let q = radius * (1. + 0.07 * sin(a * 3. + wob) + 0.04 * sin(a * 5. - wob));
            let x = self.t.site.x as f64 + 0.5 + cos(a) * q;
            let z = self.t.site.z as f64 + 0.5 + sin(a) * q;
            let w = self.at(floor(x), floor(z));
            let bad = w[0] < SEA as f64 + 1.4 || w[1] < 3. || y0 >= 0. && (w[0] - y0).abs() > 2.2 || self.t.lots.iter().any(|o| within(&o.area, x, z, 3.));
            y0 = w[0];
            if bad || l.len() >= 34 {
                let e = l.last().copied();
                self.pave(std::mem::take(&mut l));
                if bad {
                    continue;
                }
                l.extend(e);
            }
            l.push([x, z, -sin(a), cos(a)]);
        }
        self.pave(l);
    }
    fn branch(&mut self) {
        if self.streets.is_empty() {
            return;
        }
        let n = self.streets.len() as i32;
        let r = &mut self.draw.r;
        let s = &self.streets[r.index(if self.t.site.size == LARGE { n } else { n.min(5) }) as usize];
        let p = s[s.len() / 2 + r.index((s.len() as i32 / 4).max(1)) as usize];
        let a = atan2(p[3], p[2]) + if r.yes() { 1.35 } else { -1.35 };
        let len = (24 + r.index(12)) as f64;
        self.street(p[0], p[1], a, 2., len);
    }
    /// A short straight way between two points.
    pub fn walk(&mut self, x0: f64, z0: f64, x1: f64, z1: f64) {
        let d = hypot(x1 - x0, z1 - z0);
        let mut t = 0.;
        while t <= d {
            self.paths.push([x0 + (x1 - x0) * t / d, z0 + (z1 - z0) * t / d]);
            t += 1.5;
        }
    }
    /// Sets a building down and leads a way from its door to the road.
    fn join(&mut self, l: Lot) {
        let (x, z) = (l.at[0], l.at[2]);
        self.t.lots.push(l);
        let to = nearest(&self.road, x as f64, z as f64, 0.5).unwrap_or([self.t.site.x as f64 + 0.5, self.t.site.z as f64 + 0.5]);
        self.walk(x as f64 + 0.5, z as f64 + 0.5, to[0], to[1]);
    }
    fn settle(&mut self, j: Job) {
        let size = self.t.site.size;
        let p = if j == Job::Guard && size > 0 { self.draw.barracks(if size == 1 { 4 } else { 6 }) } else { self.draw.build(j) };
        let turned: [House; 4] = std::array::from_fn(|t| p.turned(&self.g.w.facts, t as i32));
        let out = j == Job::Farmer || j == Job::Miller;
        let deep = matches!(j, Job::Enchanter | Job::Stargazer | Job::Guard);
        let mut l = None;
        for pass in 0..2 {
            if l.is_some() {
                break;
            }
            let mut o: Vec<usize> = (0..self.streets.len()).collect();
            self.draw.r.shuffle(&mut o);
            let most = self.streets.iter().map(Vec::len).max().unwrap_or(0);
            'search: for t in 0..most {
                for &i in &o {
                    let s = &self.streets[i];
                    let n = s.len();
                    if t >= n {
                        continue;
                    }
                    let s = s[if out {
                        n - 1 - t
                    } else if deep {
                        (t + n / 2) % n
                    } else {
                        t
                    }];
                    for e in 0..2 {
                        l = self.beside(&turned, &s, if (e == 0) == (i % 2 == 0) { 1. } else { -1. }, if pass == 0 { 2.4 } else { 3.8 });
                        if l.is_some() {
                            break 'search;
                        }
                    }
                }
            }
        }
        // no street has room: anywhere near the town will do, with a way of its own
        let (radius, plaza) = (self.t.site.radius, self.plaza as f64);
        for k in 0..260 {
            if l.is_some() {
                break;
            }
            let r = &mut self.draw.r;
            let a = r.next() * 6.2832;
            let d = plaza + 8. + r.next() * if k < 160 { radius - plaza - 18. } else { radius };
            let x = (self.t.site.x as f64 + cos(a) * d) as i32;
            let z = (self.t.site.z as f64 + sin(a) * d) as i32;
            let t = r.index(4) as usize;
            l = self.fit(&turned[t], x, z, if k < 100 { 3. } else { 5.5 }, 2.4);
        }
        if let Some(l) = l {
            self.join(l);
        }
    }
    /// The house of the ruler: as close to the square as the ground allows. It comes last and rolls its own dice, so that the rest
    /// of the town stays as it was.
    fn manor(&mut self) {
        let s = self.t.site.clone();
        let f = &self.g.w.facts;
        let p = Houses::new(f, s.style, Random::new(s.seed as i64 * 31 + 7), s.colors[0], s.colors[1]).build(Job::Ruler);
        let q: [House; 4] = std::array::from_fn(|t| p.turned(f, t as i32));
        for pass in 0..3 {
            let mut d = (self.plaza + 14) as f64;
            while d < s.radius - 8. + (pass * 6) as f64 {
                for i in 0..40 {
                    let a = i as f64 * 0.15708 + (s.seed % 7) as f64;
                    let (nx, nz) = (cos(a), sin(a));
                    let l = self.fit(&q[facing(nx, nz) as usize], floor(s.x as f64 + nx * d), floor(s.z as f64 + nz * d), [2.8, 4., 6.][pass], 1.9);
                    if let Some(l) = l {
                        return self.join(l);
                    }
                }
                d += 2.5;
            }
        }
    }
    /// In two towns of five some of the houses belong to lizard folk, first of all where their old trades are needed. Their doors are higher.
    pub fn share(&mut self) {
        let s = &self.t.site;
        self.t.mixed = self.g.w.n.hash(s.x, s.z, 711) < 0.42;
        if !self.t.mixed {
            return;
        }
        let most = 2 + s.size * 2;
        let mut homes = 0;
        let mut q = Random::new(s.seed as i64 * 17 + 3);
        let mut order: Vec<usize> = (0..self.t.lots.len()).collect();
        q.shuffle(&mut order);
        for pass in 0..2 {
            for &i in &order {
                if homes >= most {
                    return;
                }
                let o = &mut self.t.lots[i];
                let j = o.p.job;
                if o.scaly > 0 || o.p.beds.is_empty() || j == Job::Ruler {
                    continue;
                }
                let k = match j {
                    Job::Mason => 0,
                    Job::Herbalist => 1,
                    Job::Fisher => 2,
                    Job::Potter => 3,
                    Job::Stargazer => 4,
                    Job::Villager => q.index(5),
                    _ => continue,
                };
                if pass == 0 && j == Job::Villager {
                    continue;
                }
                o.scaly = k + 1;
                homes += 1;
                for c in o.p.b.cells.clone() {
                    if c[3] & 255 == DOOR && c[1] == 1 {
                        let v = o.p.b.get(c[0], 2, c[2]);
                        if self.g.w.facts.k(v & 255) == K_CUBE {
                            o.p.b.set(c[0], 2, c[2], AIR);
                        }
                    }
                }
            }
        }
    }
    fn beside(&mut self, p: &[House; 4], s: &[f64; 4], e: f64, relief: f64) -> Option<Lot> {
        let (nx, nz) = (-s[3] * e, s[2] * e);
        let ax = nx.abs() > nz.abs();
        let p = &p[facing(nx, nz) as usize];
        let q = 3.6 / (if ax { nx } else { nz }).abs().max(0.72);
        let sign = |v: f64| if v == 0. { v } else { v.signum() };
        let x = floor(s[0] + if ax { sign(nx) * q } else { 0. });
        let z = floor(s[1] + if ax { 0. } else { sign(nz) * q });
        let mut l = self.fit(p, x, z, relief, 1.9);
        // where a road runs askew the corners of a house would stand on it: further back there is room
        if self.g.w.style.wilds {
            for back in [2, 4, 6] {
                if l.is_some() {
                    break;
                }
                l = self.fit(p, x + if ax { sign(nx) as i32 * back } else { 0 }, z + if ax { 0 } else { sign(nz) as i32 * back }, relief, 1.9);
            }
        }
        l
    }
    fn stalls(&mut self) {
        let s = &self.t.site;
        let (cx, cz) = (s.x as f64 + 0.5, s.z as f64 + 0.5);
        let n = 1 + s.size + self.draw.r.index(2);
        let a0 = self.draw.r.next() * 6.28;
        let mut made = 0;
        for i in 0..72 {
            if made >= n {
                break;
            }
            let a = a0 + i as f64 * 2.4;
            let d = (self.plaza - 2) as f64 + (i / 14) as f64 * 1.5;
            let (nx, nz) = (cos(a), sin(a));
            let j = if made == 0 {
                Job::Merchant
            } else {
                let kind = if self.draw.r.yes() { 2 } else { 1 };
                trades(kind, &mut self.draw.r)[0]
            };
            let p = self.draw.stall(j, made == 0).turned(&self.g.w.facts, facing(nx, nz));
            if let Some(l) = self.fit(&p, floor(cx + nx * d), floor(cz + nz * d), 3., 1.7) {
                self.t.lots.push(l);
                made += 1;
            }
        }
    }
    /// A trade that has both a workshop and a stall would stand twice in the town: such a stall sells what the fields give.
    fn staff(&mut self) {
        for i in 0..self.t.lots.len() {
            let l = &self.t.lots[i];
            if l.p.beds.is_empty() && l.p.work.is_some() && self.t.lots.iter().enumerate().any(|(k, o)| k != i && o.p.job == l.p.job) {
                self.t.lots[i].p.job = Job::Farmer;
            }
        }
    }
    /// Fields around a farmhouse.
    pub fn farm(&mut self, l: [i32; 4], n: i32) {
        let s = self.t.site.clone();
        let mut made = 0;
        for k in 0..120 {
            if made >= n {
                break;
            }
            let r = &mut self.draw.r;
            let (w, d) = (9 + 2 * r.index(3), 9 + 2 * r.index(4));
            let a = r.next() * 6.2832;
            let q = 9. + r.next() * (14. + k as f64 * 0.15);
            let cx = ((l[0] + l[2]) as f64 / 2. + cos(a) * q) as i32;
            let cz = ((l[1] + l[3]) as f64 / 2. + sin(a) * q) as i32;
            let (x0, z0) = (cx - w / 2, cz - d / 2);
            let (x1, z1) = (x0 + w - 1, z0 + d - 1);
            if hypot((cx - s.x) as f64, (cz - s.z) as f64) < (self.plaza + 9) as f64 || self.overlaps(x0 - 1, z0 - 1, x1 + 1, z1 + 1, 2.6) {
                continue;
            }
            // nobody's way home leads through a fence
            if self.g.w.style.wilds && self.paths.iter().any(|p| within(&[x0, z0, x1, z1], p[0], p[1], 2.)) {
                continue;
            }
            let (mut lo, mut hi, mut wet): (f64, f64, bool) = (1e9, -1e9, false);
            for i in 0..=3 {
                for j in 0..=3 {
                    let v = self.at(x0 + (x1 - x0) * i / 3, z0 + (z1 - z0) * j / 3);
                    (lo, hi) = (lo.min(v[0]), hi.max(v[0]));
                    wet |= v[0] < SEA as f64 + 1.2 || v[1] < 3.;
                }
            }
            if wet || hi - lo > 4.5 {
                continue;
            }
            self.fields.push([x0, z0, x1, z1]);
            made += 1;
            let r = &mut self.draw.r;
            let crop = CROP[r.index(if s.style == houses::PINE || s.style == houses::HILL { 5 } else { 6 }) as usize];
            let other = CROP[r.index(5) as usize];
            let ax = w > d;
            let gate = if ax { cx } else { cz } + r.index(3) - 1;
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let y = self.floor(x as f64, z as f64);
                    if x == x0 || x == x1 || z == z0 || z == z1 {
                        let open = if ax { z == z1 && (x - gate).abs() < 2 } else { x == x1 && (z - gate).abs() < 2 };
                        if open {
                            self.p.paint(x, y, z, PATH, 0, 0);
                        } else {
                            self.p.paint(x, y, z, 0, sh(LOG_OAK, S_FENCE), 0);
                        }
                        continue;
                    }
                    let row = if ax { z - z0 } else { x - x0 };
                    let half = if ax { z1 - z0 } else { x1 - x0 } / 2;
                    let v = if row % 3 == 0 {
                        0
                    } else if x == cx && z == cz {
                        let side = self.draw.r.index(4);
                        at(prop::SCARECROW, side, self.draw.r.index(8))
                    } else if row < half {
                        crop
                    } else {
                        other
                    };
                    self.p.paint(x, y, z, TILTH, v, 0);
                }
            }
            let (x, z) = if ax { (cx, z0 + 3) } else { (x0 + 3, cz) };
            let y = self.floor(x as f64, z as f64);
            self.field_work.push([x, y, z, if ax { 3 } else { 1 }]);
        }
    }
    /// Is this a part of the wall? The ward is not in its place while it is built, but then nobody asks.
    fn walled(&self, x: i32, z: i32) -> bool {
        self.t.ward.as_ref().is_some_and(|w| w.on(x, z))
    }
    pub fn lamps(&mut self) {
        let s = self.t.site.clone();
        let fine = s.style != houses::PINE && s.style != houses::STEPPE && s.style != houses::FEN && s.size > 0;
        for i in 0..self.streets.len() {
            for k in (3..self.streets[i].len()).step_by(7) {
                let p = self.streets[i][k];
                let e = if k / 7 % 2 == 0 { 1. } else { -1. };
                let x = floor(p[0] - p[3] * e * 2.3);
                let z = floor(p[1] + p[2] * e * 2.3);
                if self.overlaps(x, z, x, z, 0.) || self.walled(x, z) {
                    continue;
                }
                let side = if p[3].abs() > p[2].abs() {
                    if -p[3] * e > 0. { 0 } else { 1 }
                } else if p[2] * e > 0. {
                    2
                } else {
                    3
                };
                let y = self.floor(x as f64, z as f64);
                let (v, up) = if fine { (at(prop::LAMPPOST, side, 0), 0) } else { (sh(LOG_OAK, S_FENCE), LANTERN) };
                self.p.paint(x, y, z, 0, v, up);
            }
        }
        for _ in 0..10 + s.size * 8 {
            let a = self.draw.r.next() * 6.2832;
            let d = self.plaza as f64 + self.draw.r.next() * (s.radius - self.plaza as f64 - 14.);
            let x = (s.x as f64 + cos(a) * d) as i32;
            let z = (s.z as f64 + sin(a) * d) as i32;
            if self.overlaps(x - 1, z - 1, x + 1, z + 1, 1.9) || [(0, 0), (2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|q| self.walled(x + q.0, z + q.1)) {
                continue;
            }
            const THINGS: [i32; 8] = [prop::BARREL, prop::SHRUB, prop::HAY, prop::LOGPILE, prop::CRATE, prop::SHRUB, prop::SACKS, prop::TROUGH];
            let y = self.floor(x as f64, z as f64);
            let r = &mut self.draw.r;
            let thing = THINGS[r.index(8) as usize];
            let side = r.index(4);
            let v = at(thing, side, [1, 3, 8, 10, 2][r.index(5) as usize]);
            self.p.paint(x, y, z, 0, v, 0);
        }
    }
    pub fn paint(&mut self) {
        let (sx, sz) = (self.t.site.x, self.t.site.z);
        let q = self.plaza + 2;
        for z in -q..=q {
            for x in -q..=q {
                if hypot(x as f64, z as f64) < self.plaza as f64 + 1.4 * self.g.w.n.n2((sx + x) as f64 * 0.23, (sz + z) as f64 * 0.23) {
                    self.way(sx + x, sz + z);
                }
            }
        }
        for (l, wide) in [(std::mem::take(&mut self.road), 1.75), (std::mem::take(&mut self.gateways), 1.9), (std::mem::take(&mut self.paths), 1.05)] {
            for p in &l {
                self.around(p, wide);
            }
            if wide == 1.75 {
                self.road = l;
            } else if wide == 1.05 {
                self.paths = l;
            }
        }
    }
    pub fn around(&mut self, p: &Point, wide: f64) {
        for dz in -3..=3 {
            for dx in -3..=3 {
                let (x, z) = (floor(p[0]) + dx, floor(p[1]) + dz);
                if hypot(x as f64 + 0.5 - p[0], z as f64 + 0.5 - p[1]) < wide + 0.45 * self.g.w.n.n2(x as f64 * 0.31, z as f64 * 0.31) {
                    self.way(x, z);
                }
            }
        }
    }
    pub fn way(&mut self, x: i32, z: i32) {
        if self.fields.iter().any(|q| x >= q[0] && x <= q[2] && z >= q[1] && z <= q[3]) {
            return;
        }
        let y = self.floor(x as f64, z as f64);
        self.p.paint(x, y, z, PATH, 0, 0);
    }
    /// Everyone gets a bed, a place of work and a face of their own.
    fn residents(&mut self) {
        let lots = std::mem::take(&mut self.t.lots);
        let (sx, sz) = (self.t.site.x, self.t.site.z);
        let mut free = lots.iter().filter(|l| l.p.beds.is_empty() && l.p.work.is_some());
        let mut fields = std::mem::take(&mut self.field_work).into_iter();
        let posts = self.t.ward.as_ref().map(|w| w.posts.clone());
        let guarded = posts.is_some();
        let mut posts = posts.unwrap_or_default().into_iter();
        for l in &lots {
            for (i, b) in l.p.beds.iter().enumerate() {
                let mut j = l.p.folk[i];
                let mut w = if i == 0 { l.p.work } else { None };
                let mut shop = l;
                if j == Job::Villager
                    && let Some(f) = free.next()
                {
                    (shop, j, w) = (f, f.p.job, f.p.work);
                }
                let guard = j == Job::Guard;
                let own = |o: &Lot, q: [i32; 4]| [o.at[0] + q[0], o.at[1] + q[1], o.at[2] + q[2], q[3]];
                let field = if j == Job::Farmer { fields.next() } else { None };
                let work = if guard && l.p.job == Job::Ruler {
                    own(l, l.p.posts[i & 1])
                } else if let Some(q) = field {
                    q
                } else if let Some(q) = if guard { posts.next() } else { None } {
                    q
                } else if let Some(w) = w.filter(|_| !(j == Job::Scribe || guard && l.p.job == Job::Elder)) {
                    own(shop, w)
                } else if guard && !guarded && !self.streets.is_empty() {
                    let n = self.streets.len();
                    let q = self.streets[(i as i32 + l.at[0] & 0xff) as usize % n][0];
                    let (x, z) = (q[0] as i32, q[1] as i32);
                    let side = if q[2].abs() > q[3].abs() {
                        if q[2] > 0. { 1 } else { 0 }
                    } else if q[3] > 0. {
                        3
                    } else {
                        2
                    };
                    [x, self.floor(x as f64, z as f64), z, side]
                } else {
                    [sx, -1, sz, 0] // the other guards walk along the wall
                };
                let face = self.draw.r.index(1 << 20) | if i == 0 && j != Job::Child && !guard { l.scaly << 20 } else { 0 };
                self.p.folk.push([l.at[0] + b[0], l.at[1] + b[1], l.at[2] + b[2], work[0], work[1], work[2], work[3], j as i32, face]);
            }
        }
        self.t.lots = lots;
        for i in 0..40 {
            if self.t.spots.len() >= 14 {
                break;
            }
            let a = i as f64 * 2.4;
            let d = 6.5 + self.draw.r.next() * (self.plaza - 7) as f64;
            let (x, z) = (sx as f64 + 0.5 + cos(a) * d, sz as f64 + 0.5 + sin(a) * d);
            if !self.overlaps(floor(x), floor(z), floor(x), floor(z), 0.) {
                let y = self.h(x, z);
                self.t.spots.push([x, y, z]);
            }
        }
        let doors = self.t.lots.iter().filter(|l| !l.p.beds.is_empty()).map(|l| [l.at[0] as f64 + 0.5, l.at[1] as f64, l.at[2] as f64 + 0.5]);
        self.t.spots.extend(doors);
    }
    /// Trees and boulders stay away from everything built.
    pub fn clear(&mut self) {
        let (x, z, q) = (self.t.site.x, self.t.site.z, self.plaza + 3);
        let areas = self.t.lots.iter().map(|l| (l.area, 4)).chain(self.fields.iter().map(|&a| (a, 3)));
        let square = |p: &Point| [p[0] as i32, p[1] as i32, p[0] as i32, p[1] as i32];
        let ways = self.road.iter().map(|p| (square(p), 3)).chain(self.paths.iter().map(|p| (square(p), 2)));
        for (a, m) in areas.chain(ways).chain([([x, z, x, z], q)]) {
            self.p.busy(a[0] - m, a[1] - m, a[2] + m, a[3] + m);
        }
    }
}

/// The point closest to a place, which lies at the middle of a block when off is .5.
pub fn nearest(l: &[Point], x: f64, z: f64, off: f64) -> Option<Point> {
    let (mut best, mut to) = (1e9, None);
    for q in l {
        let d = hypot(q[0] - x - off, q[1] - z - off);
        if d < best {
            (best, to) = (d, Some(*q));
        }
    }
    to
}
/// Does a point lie inside an area, or closer to it than m?
pub fn within(a: &[i32; 4], x: f64, z: f64, m: f64) -> bool {
    x > a[0] as f64 - m && x < (a[2] + 1) as f64 + m && z > a[1] as f64 - m && z < (a[3] + 1) as f64 + m
}
