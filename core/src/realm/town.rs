//! A settlement of realm/: quarters with streets of their own kind, joined by roads that look for the easy way through the land, and
//! finished houses along them. Ward (build/ward.rs) puts the wall around it.
use super::arch::Arch;
use super::civic::Civic;
use super::region::*;
use crate::build::facts::sh;
use crate::build::houses::{House, Houses, dye};
use crate::build::ids::*;
use crate::build::plan::{About, Gen, Plan};
use crate::build::town::{Draft, Lot, Realm, Town, facing, nearest, within};
use crate::build::sites::{LARGE, Site};
use crate::build::ward::Ward;
use crate::exact::{atan2, cos, hypot, sin};
use crate::java_random::Random;
use crate::world::Cell;
use std::collections::{BinaryHeap, HashMap};
use std::f64::consts::PI;

fn floor(v: f64) -> i32 {
    v.floor() as i32
}

/// The quarters: market, upper ward, temple rise, foundry, farm belt, green, fields, craft row.
const MARKET: i32 = 0;
const UPPER: i32 = 1;
const TEMPLE: i32 = 2;
const FOUNDRY: i32 = 3;
const FARMS: i32 = 4;
const GREEN: i32 = 5;
const FIELDS: i32 = 6;
const CRAFT: i32 = 7;

/// Something that has to be built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    Home,
    Shop(Job),
    Public(Civic),
}
use Want::*;

pub(super) struct Quarter {
    name: i32,
    x: f64,
    z: f64,
    /// How far its streets reach, and the size of the open place in its middle.
    reach: f64,
    pub(super) open: f64,
    /// The way out of town.
    out: f64,
}

/// A town while it is laid out.
pub(super) struct Lay<'a, 'g> {
    pub(super) d: Draft<'a, 'g>,
    a: Arch<'a>,
    tier: i32,
    r: Random,
    pub(super) q: Vec<Quarter>,
    /// By street of the draft: its quarter (-1 a road for all) and half its width.
    kind: Vec<(i32, f64)>,
    /// Ends of the roads that leave, as streets.
    gates: Vec<usize>,
    homes: usize,
    seeds: i64,
    sights: Vec<[i32; 4]>,
    /// Where stalls stand: place and side of whoever sells there.
    bridges: Vec<Vec<[f64; 4]>>,
    /// Heights along the streets, point by point.
    high: Vec<Vec<f64>>,
    /// What the ground is brought to, by pieces of sixteen blocks: x, z, height, half width.
    level: HashMap<Cell, Vec<[f64; 4]>>,
    /// Ways from doors: where they start and end.
    steps: Vec<[[f64; 3]; 2]>,
    /// The first part of the trails to other places, and the same for the gates that belong to them.
    pub(super) ends: Vec<Vec<[f64; 2]>>,
    outer: Vec<Vec<[f64; 2]>>,
    /// The ways that lead from the gates of fields to the roads.
    tracks: Vec<([i32; 4], [[f64; 2]; 2])>,
}

impl<'a> Gen<'a> {
    /// Kind 0 of realm/.
    pub fn settlement(&mut self, k: Cell) -> Option<Plan> {
        let s = (*self.w.site(self.m, k)?).clone();
        let den = self.w.den(self.m, 0, k);
        let lair = den.map_or(s.lair, |d| atan2((d.z - s.z) as f64, (d.x - s.x) as f64));
        let ends = self.w.arrivals(self.m, k);
        // on difficult ground a few houses find no place: then the streets are drawn anew, and the fullest plan stays
        let least = [4, 12, 32, 80][s.size as usize];
        let mut best: Option<(i32, Plan, Town)> = None;
        for go in 0..4 {
            let mut l = self.lay_out(s.clone(), lair, go);
            l.ends = ends.clone();
            l.make();
            let n = l.d.t.realm.as_ref().map_or(0, |r| r.buildings);
            if best.as_ref().is_none_or(|b| b.0 < n) {
                best = Some((n, l.d.p, l.d.t));
            }
            if n >= least {
                break;
            }
        }
        let (_, mut p, t) = best?;
        p.about = About::Town(t);
        Some(p)
    }
    /// An empty settlement, before anything is planned. go: which try it is.
    pub(super) fn lay_out(&mut self, s: Site, lair: f64, go: i64) -> Lay<'a, '_> {
        let w = self.w;
        let d = Draft {
            draw: Houses::new(&w.facts, s.style, Random::new(s.seed as i64), s.colors[0], s.colors[1]),
            p: Plan::new([s.x, s.y, s.z], "realm"),
            plaza: [8, 11, 13, 17][s.size as usize],
            t: Town { y: s.y, site: s.clone(), lair, lots: vec![], spots: vec![], smoke: vec![], mixed: false, ward: None, realm: None },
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
        let a = Arch { f: &w.facts, folk: s.folk, dye: [dye(s.colors[0]), dye(s.colors[1])] };
        Lay { d, a, tier: s.size, r: Random::new(s.seed as i64 * 7 + 5 + go * 7919), q: vec![], kind: vec![], gates: vec![], homes: s.seed as usize % 5, seeds: s.seed as i64 * 1000, sights: vec![], bridges: vec![], high: vec![], level: HashMap::new(), steps: vec![], ends: vec![], outer: vec![], tracks: vec![] }
    }
}

/// What a settlement needs, by quarter. trade: a merchant lives in every village, as in worlds before the realms.
fn wants(tier: i32, folk: i32, trade: bool, r: &mut Random) -> Vec<(i32, Want)> {
    use Civic::*;
    use Job::*;
    let mut l: Vec<(i32, Want)> = vec![];
    let mut put = |q: i32, w: &[Want]| l.extend(w.iter().map(|&w| (q, w)));
    let own = [Miller, Stargazer, Hunter, Candlemaker, Fisher, Carpenter][folk as usize];
    match tier {
        HAMLET => {
            put(GREEN, &[Shop(own), Shop(Farmer), Home, Home, Home]);
            if r.yes() {
                put(GREEN, &[Shop([Beekeeper, Herbalist, Potter, Smith][r.index(4) as usize])]);
            }
        }
        VILLAGE => {
            put(GREEN, &[Public(Hall), Public(Inn), Public(Second), Shop(Smith), Shop(own), Home, Home]);
            let mut more = [Baker, Herbalist, Carpenter, Tailor, Potter, Merchant, Enchanter];
            r.shuffle(&mut more);
            if trade && let Some(i) = more.iter().position(|&j| j == Merchant) {
                more.swap(0, i);
            }
            put(GREEN, &[Shop(more[0]), Home, Home]);
            put(FIELDS, &[Shop(Farmer), Shop(Farmer), Home, Home, Home, Home]);
            if r.yes() {
                put(GREEN, &[Shop(more[1])]);
            }
            for _ in 0..r.index(3) {
                put(FIELDS, &[Home]);
            }
        }
        TOWN => {
            put(MARKET, &[Public(Great), Public(Guild), Public(Inn), Public(Watch), Shop(Merchant), Shop(Baker), Shop(Tailor), Shop(Herbalist), Shop(Jeweller), Shop(own)]);
            put(UPPER, &[Public(Hall), Public(Manor), Public(Shrine), Public(Second), Shop(Child), Shop(Enchanter)]);
            put(UPPER, &[Home; 13]);
            put(CRAFT, &[Shop(Smith), Shop(Carpenter), Shop(Mason), Shop(Miller), Shop(Farmer), Shop(Farmer), Shop(Farmer)]);
            let mut more = [Potter, Gunsmith, Hunter, Miner, Fisher, Candlemaker, Beekeeper, Florist, Painter, Dollmaker, Bard];
            r.shuffle(&mut more);
            for (i, &j) in more.iter().take(4).enumerate() {
                put(if i & 1 == 0 { CRAFT } else { MARKET }, &[Shop(j)]);
            }
            put(CRAFT, &vec![Home; 4 + r.index(3) as usize]);
        }
        _ => {
            put(MARKET, &[Public(Guild), Public(Exchange), Public(Inn), Public(Inn), Public(Watch)]);
            put(MARKET, &[Merchant, Baker, Tailor, Jeweller, Florist, Herbalist, Dollmaker, Merchant, Bard, Painter, Scribe, Baker, Tailor, Fisher].map(Shop));
            put(UPPER, &[Public(Manor), Public(Hall)]);
            put(UPPER, &vec![Home; 27 + r.index(5) as usize]);
            put(TEMPLE, &[Public(Great), Public(Second), Public(Shrine), Public(Archive), Public(Infirmary), Shop(Child), Shop(Stargazer), Shop(Enchanter), Shop(Echo)]);
            put(TEMPLE, &vec![Home; 15 + r.index(4) as usize]);
            put(FOUNDRY, &[Smith, Mason, Carpenter, Gunsmith, Miner, Potter, Hewer, Kilner, Candlemaker, Smith].map(Shop));
            put(FOUNDRY, &[Public(Watch), Public(Baths), Home, Home, Home]);
            put(FARMS, &[Shop(Farmer), Shop(Farmer), Shop(Miller), Public(Granary), Shop(Farmer), Shop(Beekeeper), Shop(Farmer), Shop(Hunter), Shop(Tender), Shop(Farmer), Shop(Farmer), Public(Watch)]);
            put(FARMS, &[Home, Home]);
        }
    }
    l
}

impl<'a> Lay<'a, '_> {
    fn make(&mut self) {
        let level = match self.tier {
            HAMLET => -1,
            VILLAGE => i32::from(self.d.g.w.n.hash(self.d.t.site.x, self.d.t.site.z, 1792) < 0.5),
            _ => 2,
        };
        self.raise(level);
        self.residents();
        self.d.clear();
        self.count();
    }
    /// The same for a settlement nobody lives in any more: the buildings, but no people.
    pub(super) fn once(&mut self, level: i32) {
        self.raise(level);
        self.d.clear();
        self.count();
    }
    /// level: what stands around it. -1 nothing, 0 a fence, 1 palisades, 2 a wall of stone.
    fn raise(&mut self, level: i32) {
        let s = self.d.t.site.clone();
        self.quarters();
        // the middle of every quarter first: its open place, and what belongs beside it
        self.squares();
        self.roads();
        for i in 0..self.q.len() {
            self.lanes(i);
        }
        self.build();
        self.trim();
        self.farms();
        self.grade();
        if self.tier > VILLAGE {
            self.market();
        }
        if level >= 0 {
            self.wall(&s, level);
        }
        self.d.lamps();
        self.paint();
        self.stamp();
        self.shape();
    }

    // ------------------------------------------------------------ quarters
    fn quarters(&mut self) {
        let s = self.d.t.site.clone();
        let (x, z) = (s.x as f64 + 0.5, s.z as f64 + 0.5);
        let open = self.d.plaza as f64;
        let mut add = |name: i32, x: f64, z: f64, reach: f64, open: f64, out: f64| self.q.push(Quarter { name, x, z, reach, open, out });
        match self.tier {
            HAMLET => return add(GREEN, x, z, 34., open, 0.),
            VILLAGE => add(GREEN, x, z, 42., open, 0.),
            TOWN => add(MARKET, x, z, 46., open, 0.),
            _ => add(MARKET, x, z, 62., open, 0.),
        }
        let (n, far, reach) = [(1, 0., 0.), (1, 50., 36.), (2, 80., 46.), (4, 132., 74.)][self.tier as usize];
        // turn the town until its quarters lie on good ground
        let a0 = self.r.next() * 2. * PI;
        let mut best = (1e9, vec![]);
        for t in 0..10 {
            let a = a0 + t as f64 * 0.628 / if n == 4 { 4. } else { 1. };
            let mut l = vec![];
            let mut bad = 0.;
            for i in 0..n {
                let b = a + i as f64 * 2. * PI / n.max(2) as f64;
                let mut own = (1e9, 0., 0., 0., 0.);
                for q in [1., 0.88, 1.1] {
                    let (cx, cz) = (x + cos(b) * far * q, z + sin(b) * far * q);
                    let h = self.d.h(cx, cz);
                    let mut c = 0.;
                    for k in 0..16 {
                        let (e, r) = (k as f64 * 0.7854 + (k / 8) as f64 * 0.4, reach * [0.35, 0.8][k / 8]);
                        let o = self.d.at(floor(cx + cos(e) * r), floor(cz + sin(e) * r));
                        c += if o[0] < SEA as f64 + 1.5 || o[1] < 4. { 3. } else { (o[0] - h).abs() / r * 5. };
                    }
                    if c < own.0 {
                        own = (c, cx, cz, h, b);
                    }
                }
                bad += own.0;
                l.push(own);
            }
            if bad < best.0 {
                best = (bad, l);
            }
        }
        let mut l = best.1;
        // the temple looks down on everybody, the forges work where the water leaves
        l.sort_by(|a, b| b.3.total_cmp(&a.3));
        let names: &[i32] = match self.tier {
            VILLAGE => &[FIELDS],
            TOWN => &[UPPER, CRAFT],
            _ => &[TEMPLE, UPPER, FARMS, FOUNDRY],
        };
        for (o, &name) in l.iter().zip(names) {
            let reach = reach * match name {
                UPPER if self.tier == LARGE => 1.1,
                FOUNDRY => 0.9,
                _ => 1.,
            };
            self.q.push(Quarter { name, x: o.1, z: o.2, reach, open: open * 0.7, out: o.4 });
        }
    }
    /// Keeps the open places free, with something to look at in the middle.
    fn squares(&mut self) {
        let mut used = vec![];
        for i in 0..self.q.len() {
            let (x, z, open) = (floor(self.q[i].x), floor(self.q[i].z), self.q[i].open);
            let mut kind = self.r.index(5);
            while used.contains(&kind) && used.len() < 5 {
                kind = (kind + 1) % 5;
            }
            used.push(kind);
            let p = self.d.draw.centre(kind);
            let mut h = 0.;
            for k in 0..9 {
                h += self.d.h((x + (k % 3 - 1) * 4) as f64, (z + (k / 3 - 1) * 4) as f64) / 9.;
            }
            let y = floor(h - 0.5) + 1;
            if i == 0 {
                self.d.t.y = y - 1;
            }
            self.flat([x as f64 + 0.5, z as f64 + 0.5, y as f64 + 0.05, open]);
            if self.d.at(x, z)[1] > 3. {
                self.d.t.lots.push(Lot { p, scaly: 0, at: [x, y, z], area: [x - 4, z - 4, x + 4, z + 4] });
                self.sights.push([100 + kind, x, y, z]);
            }
            let q = open as i32 - 2;
            for dz in (-q..=q).step_by(2) {
                for dx in (-q..=q).step_by(2) {
                    if hypot(dx as f64, dz as f64) < open - 1.5 {
                        self.mark([(x + dx) as f64 + 0.5, (z + dz) as f64 + 0.5]);
                    }
                }
            }
        }
    }
    /// Nothing may be built here.
    fn mark(&mut self, q: [f64; 2]) {
        self.d.road_at.entry((floor(q[0]) >> 4, floor(q[1]) >> 4)).or_default().push(q);
    }

    // ------------------------------------------------------------ streets
    fn street(&mut self, l: Vec<[f64; 4]>, quarter: i32, wide: f64) -> bool {
        if l.len() < 5 {
            return false;
        }
        for p in &l {
            self.d.road.push([p[0], p[1]]);
            let e = wide - 1.75;
            self.mark([p[0], p[1]]);
            if e > 0.2 {
                self.mark([p[0] - p[3] * e, p[1] + p[2] * e]);
                self.mark([p[0] + p[3] * e, p[1] - p[2] * e]);
            }
        }
        let h = self.profile(&l);
        for (p, h) in l.iter().zip(&h) {
            self.flat([p[0], p[1], *h, wide]);
        }
        self.high.push(h);
        self.d.streets.push(l);
        self.kind.push((quarter, wide));
        true
    }
    fn flat(&mut self, p: [f64; 4]) {
        self.level.entry((floor(p[0]) >> 4, floor(p[1]) >> 4)).or_default().push(p);
    }
    /// Height of the streets around a place, and how far it is from their edge. None when there is no street within reach.
    fn road_height(&self, x: f64, z: f64, reach: f64) -> Option<(f64, f64)> {
        let (i, j) = (floor(x) >> 4, floor(z) >> 4);
        let (mut near, mut sum, mut all) = (reach, 0., 0.);
        // squares are wider than a piece
        for a in i - 2..=i + 2 {
            for b in j - 2..=j + 2 {
                for q in self.level.get(&(a, b)).into_iter().flatten() {
                    let d = (hypot(q[0] - x, q[1] - z) - q[3]).max(0.);
                    if d < reach {
                        near = near.min(d);
                        let w = 1. / (0.4 + d * d);
                        let w = w * w;
                        sum += q[2] * w;
                        all += w;
                    }
                }
            }
        }
        (all > 0.).then(|| (near, sum / all))
    }
    /// How high a street runs: as the land does, but never steeper than people like to walk, and level with what it meets.
    fn profile(&mut self, l: &[[f64; 4]]) -> Vec<f64> {
        let n = l.len();
        let mut own: Vec<f64> = l.iter().map(|p| self.d.h(p[0], p[1]).max(SEA as f64 + 1.6)).collect();
        let pin: Vec<bool> = (0..n).map(|i| {
            let q = self.road_height(l[i][0], l[i][1], 1.5).filter(|q| q.0 < 1.);
            if let Some(q) = q {
                own[i] = q.1;
            }
            q.is_some()
        }).collect();
        smooth(&own, &pin)
    }
    /// Brings the ground of streets and squares to its height, before anything else is measured on it.
    fn grade(&mut self) {
        self.level.retain(|_, l| {
            l.retain(|q| q[3] > 6.);
            !l.is_empty()
        });
        for i in 0..self.d.streets.len() {
            for k in 0..self.d.streets[i].len() {
                let p = self.d.streets[i][k];
                self.flat([p[0], p[1], self.high[i][k], self.kind[i].1]);
            }
        }
        for [a, b] in std::mem::take(&mut self.steps) {
            let n = (hypot(b[0] - a[0], b[2] - a[2]) as i32).max(1);
            for i in 0..=n {
                let t = i as f64 / n as f64;
                self.flat([a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t, a[1] + (b[1] - a[1]) * t, 1.2]);
            }
        }
        let mut todo = std::collections::BTreeSet::new();
        for q in self.level.values().flatten() {
            let r = (q[3] + 7.) as i32;
            for z in -r..=r {
                for x in -r..=r {
                    if x * x + z * z <= r * r {
                        todo.insert((floor(q[0]) + x, floor(q[1]) + z));
                    }
                }
            }
        }
        for (x, z) in todo {
            let [h, edge] = self.d.at(x, z);
            if h < SEA as f64 + 0.9 {
                continue;
            }
            let Some((u, r)) = self.road_height(x as f64 + 0.5, z as f64 + 0.5, 7.5) else { continue };
            let to = h.clamp(r - 0.42 * u - 0.05 * u * u, r + 0.45 * u + 0.07 * u * u);
            // nothing may dig into the bed of a river
            if (to - h).abs() < 0.04 || edge < 2.5 && to < h {
                continue;
            }
            self.d.land.insert((x, z), [to, edge]);
            let from = self.d.p.level.get(&(x, z)).map_or(h as f32, |q| q[0]);
            self.d.p.level.insert((x, z), [from, to as f32]);
        }
        for i in 0..self.d.field_work.len() {
            let q = self.d.field_work[i];
            self.d.field_work[i][1] = self.d.floor(q[0] as f64, q[2] as f64);
        }
    }
    /// The same for the ground around houses. Where a street runs it stays as it is.
    fn shape(&mut self) {
        for ((x, z), [y, d]) in std::mem::take(&mut self.d.p.soil) {
            if self.d.p.foot.contains(&(x, z)) {
                continue;
            }
            let [h, edge] = self.d.at(x, z);
            if h < SEA as f64 + 0.9 || d > 160 && self.road_height(x as f64 + 0.5, z as f64 + 0.5, 1.).is_some_and(|q| q.0 < 0.3) {
                continue;
            }
            let (t, u) = (y as f64 + 0.05, (d as f64 / 100. - 1.).max(0.));
            let to = h.clamp(t - 0.2 * u - 0.16 * u * u, t + 0.22 * u + 0.2 * u * u);
            if (to - h).abs() < 0.04 || edge < 2.5 && to < h {
                continue;
            }
            let from = self.d.p.level.get(&(x, z)).map_or(h as f32, |q| q[0]);
            self.d.p.level.insert((x, z), [from, to as f32]);
            self.d.p.grow(x, z);
        }
    }
    /// Does a street that is already there run this close?
    fn road(&self, x: f64, z: f64, m: f64) -> bool {
        let (i, j) = (floor(x) >> 4, floor(z) >> 4);
        (i - 1..=i + 1).any(|i| (j - 1..=j + 1).any(|j| self.d.road_at.get(&(i, j)).into_iter().flatten().any(|q| hypot(q[0] - x, q[1] - z) < m)))
    }
    fn blocked(&self, x: f64, z: f64, m: f64) -> bool {
        self.d.t.lots.iter().any(|l| within(&l.area, x, z, m))
    }
    /// The easiest way from one place to another: around hills and water, but over a bridge when there is no way around.
    fn route(&mut self, a: [f64; 2], b: [f64; 2]) -> Vec<[f64; 4]> {
        const G: f64 = 5.;
        let cell = |p: [f64; 2]| ((p[0] / G).floor() as i32, (p[1] / G).floor() as i32);
        let (from, to) = (cell(a), cell(b));
        let mid = |c: Cell| ((c.0 as f64 + 0.5) * G, (c.1 as f64 + 0.5) * G);
        let mut seen: HashMap<Cell, (f64, Cell)> = HashMap::from([(from, (0., from))]);
        let mut open = BinaryHeap::from([(std::cmp::Reverse(0i64), from)]);
        let wet = |o: [f64; 2]| o[0] < SEA as f64 + 1. || o[1] < 1.5;
        let mut steps = 0;
        while let Some((_, c)) = open.pop() {
            steps += 1;
            if c == to || steps > 9000 {
                break;
            }
            let cost = seen[&c].0;
            let (x, z) = mid(c);
            let h = self.d.at(floor(x), floor(z));
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (c.0 + dx, c.1 + dz);
                let (u, v) = mid(n);
                let o = self.d.at(floor(u), floor(v));
                let len = G * if dx != 0 && dz != 0 { 1.4142 } else { 1. };
                let rise = (o[0] - h[0]).abs() / len;
                let mut k = if wet(o) || wet(h) { len * 5. } else { len * (1. + rise * rise * 60.) };
                if n != to && self.blocked(u, v, 3.) {
                    k += 60.;
                }
                k += self.d.g.w.n.hash(n.0, n.1, 1790) * 2.;
                // where a road is already nobody makes another beside it
                if self.road(u, v, 4.) {
                    k *= 0.45;
                }
                let k = cost + k;
                if seen.get(&n).is_none_or(|s| k < s.0) {
                    seen.insert(n, (k, c));
                    let left = hypot((n.0 - to.0) as f64, (n.1 - to.1) as f64) * G;
                    open.push((std::cmp::Reverse(((k + left) * 64.) as i64), n));
                }
            }
        }
        let mut l = vec![b];
        let mut c = to;
        while let Some(&(_, p)) = seen.get(&c) {
            if p == c {
                break;
            }
            c = p;
            if c != from {
                l.push(mid(c).into());
            }
        }
        l.push(a);
        l.reverse();
        for _ in 0..3 {
            let o = l.clone();
            for i in 1..l.len() - 1 {
                l[i] = [(o[i - 1][0] + o[i][0] * 2. + o[i + 1][0]) / 4., (o[i - 1][1] + o[i][1] * 2. + o[i + 1][1]) / 4.];
            }
        }
        even(&l)
    }
    /// The roads everybody uses: from quarter to quarter, around the middle, and out into the world.
    fn roads(&mut self) {
        let wide = [1.75, 2.1, 2.7, 3.1][self.tier as usize];
        let s = self.d.t.site.clone();
        let n = self.q.len();
        let mid: Vec<[f64; 2]> = self.q.iter().map(|q| [q.x, q.z]).collect();
        // out through the quarters, so that nobody has to pass the market
        let mut outs: Vec<([f64; 2], f64)> = (1..n).map(|i| (mid[i], self.q[i].out)).collect();
        let more = [2, 2, 2, 0][self.tier as usize];
        let turn = self.r.next();
        for i in 0..more {
            let a = outs.first().map_or(turn * 6.28, |o| o.1) + if self.tier == TOWN { PI / 2. } else { PI } * (i * 2 + 1) as f64 / if self.tier == VILLAGE { 1.6 } else { 1. };
            outs.push((mid[0], a));
        }
        let rim = super::trail::rim(&s, self.tier);
        // every trail gets a gate of its own; the other ways out go where there is none
        let mut ends = std::mem::take(&mut self.ends);
        ends.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]).then(a[0][1].total_cmp(&b[0][1])));
        let angle = |p: &[f64; 2]| atan2(p[1] - s.z as f64 - 0.5, p[0] - s.x as f64 - 0.5);
        let apart = |a: f64, b: f64| {
            let d = (a - b).rem_euclid(2. * PI);
            d.min(2. * PI - d)
        };
        for q in &ends {
            let p = &q[0];
            let from = (1..n).filter(|&i| apart(self.q[i].out, angle(p)) < 0.9).min_by(|&a, &b| apart(self.q[a].out, angle(p)).total_cmp(&apart(self.q[b].out, angle(p)))).unwrap_or(0);
            let l = self.route(mid[from], *p);
            if self.street(l, -1, wide - 0.35) {
                self.gates.push(self.d.streets.len() - 1);
                self.outer.push(q.clone());
            }
        }
        outs.retain(|o| ends.iter().all(|p| apart(o.1, angle(&p[0])) > 0.75));
        outs.truncate(5usize.saturating_sub(ends.len()));
        for (from, a) in outs {
            // where the land lets a road leave
            let mut best = (1e9, [0.; 2]);
            for k in -4..=4 {
                let a = a + k as f64 * 0.1;
                let p = [s.x as f64 + cos(a) * rim, s.z as f64 + sin(a) * rim];
                let o = self.d.at(floor(p[0]), floor(p[1]));
                let c = (k as f64).abs() * 0.4 + if o[0] < SEA as f64 + 1.5 || o[1] < 6. { 50. } else { (o[0] - self.d.h(from[0], from[1])).abs() * 0.3 };
                if c < best.0 {
                    best = (c, p);
                }
            }
            if best.0 < 40. {
                let l = self.route(from, best.1);
                if self.street(l, -1, wide - 0.35) {
                    self.gates.push(self.d.streets.len() - 1);
                }
            }
        }
        for i in 1..n {
            let l = self.route(mid[0], mid[i]);
            self.street(l, -1, wide);
        }
        if n > 2 {
            // the way around: from quarter to quarter in the order in which they lie
            let mut o: Vec<usize> = (1..n).collect();
            o.sort_by(|&a, &b| self.q[a].out.total_cmp(&self.q[b].out));
            for i in 0..o.len() {
                let (a, b) = (o[i], o[(i + 1) % o.len()]);
                if n == 3 && i == 1 {
                    break;
                }
                if n == 3 {
                    // two quarters: the second way bends around the market
                    let e = self.q[a].out + PI / 2.;
                    let by = [mid[0][0] + cos(e) * 52., mid[0][1] + sin(e) * 52.];
                    let l = self.route(mid[a], by);
                    self.street(l, a as i32, wide - 0.6);
                    let l = self.route(by, mid[b]);
                    self.street(l, b as i32, wide - 0.6);
                } else {
                    let l = self.route(mid[a], mid[b]);
                    self.street(l, if i & 1 == 0 { a } else { b } as i32, wide - 0.6);
                }
            }
        }
    }
    /// A lane that leaves a place in a direction, bends as it likes and gives way to water, slopes and houses.
    fn lane(&mut self, q: usize, x: f64, z: f64, a: f64, len: f64, bend: f64, crooked: f64) -> [f64; 3] {
        let (mut x, mut z, mut dir, mut d) = (x, z, a, 0.);
        let mut l = vec![];
        while d < len {
            l.push([x, z, cos(dir), sin(dir)]);
            // it ends where it meets another street
            if d > 13. && self.road(x, z, 7.) {
                if let Some(q) = nearest(&self.d.road, x, z, 0.) {
                    self.d.walk(x, z, q[0], q[1]);
                }
                break;
            }
            let y = self.d.h(x, z);
            let want = a + bend * d;
            let (mut bs, mut bd) = (1e9, dir);
            for k in -4..=4 {
                let e = dir + k as f64 * 0.1;
                let (u, v) = (x + cos(e) * 6., z + sin(e) * 6.);
                let w = self.d.at(floor(u), floor(v));
                let mut c = (w[0] - y).abs() * 0.6 + (e - want).abs() * 0.7 + self.r.next() * (0.08 + crooked);
                if w[0] < SEA as f64 + 1.4 || w[1] < 3. {
                    c += 50.;
                }
                if self.blocked(u, v, 3.) {
                    c += 20.;
                }
                if c < bs {
                    (bs, bd) = (c, e);
                }
            }
            if bs > 12. || (self.d.h(x + cos(bd) * 2., z + sin(bd) * 2.) - y).abs() > 2.2 {
                break;
            }
            dir = bd;
            x += cos(dir) * 2.;
            z += sin(dir) * 2.;
            d += 2.;
        }
        self.street(l, q as i32, 1.75);
        [x, z, dir]
    }
    /// A piece of a ring. It leaves out what is wet, steep or taken.
    fn arc(&mut self, q: usize, [cx, cz]: [f64; 2], radius: f64, from: f64, to: f64) {
        let n = ((to - from).abs() * radius / 2.) as i32;
        let mut l: Vec<[f64; 4]> = vec![];
        let mut y0 = -1.;
        let wob = self.r.next() * 6.28;
        for i in 0..=n {
            let a = from + (to - from) * i as f64 / n as f64;
            let r = radius * (1. + 0.05 * sin(a * 3. + wob));
            let (x, z) = (cx + cos(a) * r, cz + sin(a) * r);
            let w = self.d.at(floor(x), floor(z));
            let bad = w[0] < SEA as f64 + 1.4 || w[1] < 3. || y0 > 0. && (w[0] - y0).abs() > 2.2 || self.blocked(x, z, 3.);
            y0 = w[0];
            if bad || l.len() < 3 && self.road(x, z, 5.) || l.len() > 5 && self.road(x, z, 3.) {
                self.street(std::mem::take(&mut l), q as i32, 1.75);
                continue;
            }
            l.push([x, z, -sin(a), cos(a)]);
        }
        self.street(l, q as i32, 1.75);
    }
    /// The streets of a quarter: every people has its own way, and two arrangements of it.
    fn lanes(&mut self, i: usize) {
        let Quarter { x, z, reach, open, out, .. } = self.q[i];
        let c = [x, z];
        let turn = self.r.next() * 0.6;
        let second = (self.d.t.site.seed as usize + i) & 1 == 1;
        let from = open - 1.;
        let spoke = |s: &mut Self, a: f64, len: f64, bend: f64, crooked: f64| s.lane(i, x + cos(a) * from, z + sin(a) * from, a, len, bend, crooked);
        match (self.d.t.site.folk, second) {
            // around an orchard, and out between the fields
            (GREENWAKE, false) => {
                self.arc(i, c, reach * 0.52, turn, turn + 2. * PI);
                for k in 0..5 {
                    spoke(self, out + 0.6 + k as f64 * 1.257 + turn, reach * 0.95, 0.004, 0.12);
                }
            }
            (GREENWAKE, true) => {
                for k in 0..4 {
                    let e = spoke(self, out + 0.5 + k as f64 * 1.57 + turn, reach * 0.6, 0.008, 0.12);
                    self.lane(i, e[0], e[1], e[2] + 0.65, reach * 0.5, 0.006, 0.12);
                    self.lane(i, e[0], e[1], e[2] - 0.75, reach * 0.5, -0.006, 0.12);
                }
                self.arc(i, c, reach * 0.5, turn, turn + 2.4);
            }
            // crescents one behind the other
            (STARFALL, false) => {
                self.arc(i, c, reach * 0.42, out - 1.9, out + 1.9);
                self.arc(i, c, reach * 0.86, out - 1.5, out + 1.5);
                for k in -1..=1 {
                    spoke(self, out + k as f64 * 1.1, reach, 0., 0.02);
                }
                spoke(self, out + PI + 0.5, reach * 0.8, 0.01, 0.02);
            }
            (STARFALL, true) => {
                for k in 0..3 {
                    let e = out + PI;
                    let d = reach * (0.35 + k as f64 * 0.32);
                    self.arc(i, [x + cos(e) * reach, z + sin(e) * reach], reach + d, out - 0.62, out + 0.62);
                }
                self.arc(i, c, reach * 0.55, out + 1.7, out + 4.6);
                spoke(self, out, reach, 0., 0.02);
                spoke(self, out + 2.2, reach * 0.7, 0., 0.02);
                spoke(self, out - 2.2, reach * 0.7, 0., 0.02);
            }
            // crooked, and never straight to the next house
            (THORNWATCH, false) => {
                for k in 0..5 {
                    let bend = if k & 1 == 0 { 0.02 } else { -0.02 };
                    let e = spoke(self, out + 0.4 + k as f64 * 1.257 + turn, reach * 0.62, bend, 0.5);
                    self.lane(i, e[0], e[1], e[2] + bend.signum() * 1.2, reach * 0.55, -bend, 0.5);
                }
            }
            (THORNWATCH, true) => {
                // one lane that winds around the court, further and further out
                let mut l = vec![];
                for k in 0..(reach * 5.2) as i32 {
                    let t = k as f64 / (reach * 5.2);
                    let (a, r) = (turn + out + t * 4. * PI, open + 3. + (reach - open) * t);
                    l.push([x + cos(a) * r, z + sin(a) * r]);
                }
                let l = even(&l);
                for p in l.chunks(24) {
                    let good: Vec<[f64; 4]> = p.iter().copied().take_while(|p| self.d.at(floor(p[0]), floor(p[1]))[1] > 4. && !self.blocked(p[0], p[1], 3.)).collect();
                    self.street(good, i as i32, 1.75);
                }
                for k in 0..3 {
                    spoke(self, out + 1. + k as f64 * 2.09, reach * 0.95, 0.01, 0.4);
                }
            }
            // a street for processions, and quieter ones across it
            (ASHENVEIL, false) => {
                for k in 0..2 {
                    let a = out + k as f64 * PI;
                    let (ux, uz) = (cos(a), sin(a));
                    self.lane(i, x + ux * from, z + uz * from, a, reach, 0., 0.);
                    for d in [0.45, 0.85] {
                        for e in [1.57, -1.57] {
                            self.lane(i, x + ux * reach * d, z + uz * reach * d, a + e, reach * (1.15 - d * 0.5), 0., 0.);
                        }
                    }
                }
                for e in [1.57, -1.57] {
                    self.lane(i, x + cos(out + e) * from, z + sin(out + e) * from, out + e, reach * 0.9, 0., 0.);
                }
            }
            (ASHENVEIL, true) => {
                let h = reach * 0.5;
                for k in 0..4 {
                    let a = out + k as f64 * PI / 2.;
                    let (px, pz) = (x + cos(a) * h - cos(a + PI / 2.) * h, z + sin(a) * h - sin(a + PI / 2.) * h);
                    self.lane(i, px, pz, a + PI / 2., h * 2., 0., 0.);
                    self.lane(i, x + cos(a) * from, z + sin(a) * from, a, reach, 0., 0.);
                    let b = a + PI / 4.;
                    self.lane(i, x + cos(b) * h * 1.42, z + sin(b) * h * 1.42, b - PI / 4., reach * 0.5, 0., 0.);
                }
            }
            // lanes down to the water, side by side
            (BLACKHARBOR, v) => {
                let low = self.lowest(x, z, reach);
                let (ux, uz) = (cos(low), sin(low));
                let (px, pz) = (-uz, ux);
                let gap = if v { 26. } else { 31. };
                let n = (reach / gap) as i32;
                for k in -n..=n {
                    let o = k as f64 * gap;
                    let up = if k == 0 { from } else { -reach * 0.75 };
                    self.lane(i, x + px * o + ux * up, z + pz * o + uz * up, low + if v { 0.08 * k as f64 } else { 0. }, reach * 1.6 - up.max(0.), 0., 0.04);
                }
                // the quay along the shore and the ridge way above it
                for d in if v { [0.75, -0.2, -0.78] } else { [0.55, -0.4, -0.85] } {
                    let e = low + PI / 2.;
                    self.lane(i, x + ux * reach * d - px * reach * 0.9, z + uz * reach * d - pz * reach * 0.9, e, reach * 1.8, 0., 0.03);
                }
            }
            // courts that keep the wind out
            (_, v) => {
                let n = if reach > 60. { 5 } else if reach > 40. { 3 } else { 2 };
                let small = if v { 17. } else { 14. };
                for k in 0..n {
                    let a = out + turn + k as f64 * 2. * PI / n as f64;
                    let d = reach * 0.66;
                    let o = [x + cos(a) * d, z + sin(a) * d];
                    spoke(self, a, d - open - small + 2., 0., 0.05);
                    self.arc(i, o, small, a + PI, a + 3. * PI);
                    if v {
                        self.lane(i, o[0] + cos(a) * small, o[1] + sin(a) * small, a + 0.3, reach * 0.4, 0., 0.05);
                    }
                }
                self.arc(i, c, reach * if v { 0.45 } else { 1.02 }, turn, turn + 2. * PI);
            }
        }
    }
    /// The way down from a place.
    fn lowest(&mut self, x: f64, z: f64, r: f64) -> f64 {
        let mut best = (1e9, 0.);
        for k in 0..16 {
            let a = k as f64 * PI / 8.;
            let h = self.d.h(x + cos(a) * r, z + sin(a) * r) + self.d.h(x + cos(a) * r * 1.5, z + sin(a) * r * 1.5);
            if h < best.0 {
                best = (h, a);
            }
        }
        best.1
    }

    // ------------------------------------------------------------ buildings
    fn seed(&mut self) -> i64 {
        self.seeds += 1;
        self.seeds
    }
    fn drawn(&mut self, w: Want) -> House {
        let seed = self.seed();
        match w {
            Home => {
                self.homes += 1;
                self.a.home(seed, self.homes)
            }
            Shop(j) => {
                let n = self.r.index(5) as usize;
                self.a.shop(seed, j, n)
            }
            Public(c) => self.a.civic(seed, c),
        }
    }
    fn build(&mut self) {
        let mut all = wants(self.tier, self.d.t.site.folk, self.d.g.w.style.vast, &mut self.r);
        // public buildings choose first, then the workshops
        let trade = self.d.g.w.style.vast && self.tier == VILLAGE;
        all.sort_by_key(|w| match w.1 {
            Public(Civic::Great | Civic::Second) => 0,
            Public(_) => 1,
            Shop(Job::Merchant) if trade => 0,
            Shop(_) => 2,
            Home => 3,
        });
        let mut left = vec![];
        for (q, w) in all {
            let i = self.q.iter().position(|o| o.name == q).unwrap_or(0);
            if !self.place(i, w) {
                left.push((i, w));
            }
        }
        // where the streets are full the town grows another lane
        let more = [6, 14, 34, 50][self.tier as usize];
        for _ in 0..more {
            if left.is_empty() {
                break;
            }
            let (i, _) = left[self.r.index(left.len() as i32) as usize];
            if self.branch(i) {
                left.retain(|&(i, w)| !self.place(i, w));
            }
        }
        // and at last there are always those who build behind the others
        let least = COUNT[self.tier as usize][0] + [0, 1, 3, 6][self.tier as usize];
        left.retain(|&(_, w)| !self.anywhere(w));
        for _ in 0..24 {
            if self.finished() >= least {
                break;
            }
            self.anywhere(Home);
        }
    }
    /// Lanes end at the last house that stands beside them.
    fn trim(&mut self) {
        let last = |l: &[[f64; 4]], s: &Self| l.iter().rposition(|p| s.d.t.lots.iter().any(|l| l.p.rooms > 0 && within(&l.area, p[0], p[1], 7.)));
        for i in 0..self.d.streets.len() {
            if self.kind[i].0 < 0 || self.tier == HAMLET && self.gates.contains(&i) {
                continue;
            }
            let l = &self.d.streets[i];
            let n = last(l, self).map_or(0, |n| (n + 3).min(l.len()));
            // one that leads to another street stays whole
            let end = l[l.len() - 1];
            if n * 2 < l.len() || !self.d.streets.iter().enumerate().any(|(k, o)| k != i && o.iter().any(|p| hypot(p[0] - end[0], p[1] - end[1]) < 7.)) {
                self.d.streets[i].truncate(n);
                self.high[i].truncate(n);
            }
        }
        self.d.road = self.d.streets.iter().flatten().map(|p| [p[0], p[1]]).collect();
    }
    /// A side lane from one of the streets of a quarter.
    fn branch(&mut self, i: usize) -> bool {
        let near: Vec<usize> = (0..self.d.streets.len()).filter(|&s| self.kind[s].0 == i as i32 || self.kind[s].0 < 0).collect();
        let (x, z, reach) = (self.q[i].x, self.q[i].z, self.q[i].reach);
        for _ in 0..8 {
            if near.is_empty() {
                return false;
            }
            let s = near[self.r.index(near.len() as i32) as usize];
            let p = self.d.streets[s][self.r.index(self.d.streets[s].len() as i32) as usize];
            if hypot(p[0] - x, p[1] - z) > reach * 1.2 {
                continue;
            }
            let a = atan2(p[3], p[2]) + if self.r.yes() { 1.45 } else { -1.45 };
            // it has to lead somewhere: nothing may stand or run beside it
            let (u, v) = (p[0] + cos(a) * 17., p[1] + sin(a) * 17.);
            if self.d.overlaps(floor(u) - 4, floor(v) - 4, floor(u) + 4, floor(v) + 4, 6.) {
                continue;
            }
            let n = self.d.streets.len();
            let len = 26. + self.r.next() * 18.;
            self.lane(i, p[0], p[1], a, len, 0.004, 0.1);
            if self.d.streets.len() > n {
                return true;
            }
        }
        false
    }
    fn anywhere(&mut self, w: Want) -> bool {
        let p = self.drawn(w);
        let f = &self.d.g.w.facts;
        let turned: [House; 4] = std::array::from_fn(|t| p.turned(f, t as i32));
        let s = self.d.t.site.clone();
        for k in 0..420 {
            let a = self.r.next() * 6.2832;
            let d = self.q[0].open + 8. + self.r.next() * (s.radius * if k < 160 { 0.85 } else { 1. } - self.q[0].open - 14.);
            let (x, z) = (s.x as f64 + cos(a) * d, s.z as f64 + sin(a) * d);
            let Some(to) = nearest(&self.d.road, x, z, 0.5) else { return false };
            let t = facing(x - to[0], z - to[1]) as usize;
            if let Some(l) = self.d.fit(&turned[t], floor(x), floor(z), if k < 100 { 3. } else if k < 260 { 5.5 } else { 9.5 }, 2.2).filter(|l| self.inside(l)) {
                // the way to its door may not lead through a house or over a river
                let areas: Vec<_> = self.d.t.lots.iter().map(|l| (l.area, 0.)).collect();
                if free(&mut self.d, &areas, to, [x, z]) {
                    self.settle(l, w);
                    return true;
                }
            }
        }
        false
    }
    fn finished(&self) -> usize {
        self.d.t.lots.iter().filter(|l| l.p.rooms > 0 && l.p.sound).count()
    }
    fn place(&mut self, i: usize, w: Want) -> bool {
        let p = self.drawn(w);
        let f = &self.d.g.w.facts;
        let turned: [House; 4] = std::array::from_fn(|t| p.turned(f, t as i32));
        let Quarter { x, z, open, reach, .. } = self.q[i];
        let outside = matches!(w, Shop(Job::Farmer | Job::Miller | Job::Hunter | Job::Beekeeper));
        let square = matches!(w, Public(Civic::Watch | Civic::Granary | Civic::Baths));
        let mut found = None;
        if let Public(_) = w
            && !square
        {
            // on the open place, looking at it
            let mut best = 1e9;
            for k in 0..32 {
                let a = k as f64 * PI / 16.;
                let (nx, nz) = (cos(a), sin(a));
                for far in [0., 3., 7.] {
                    let d = (open + 1.5 + far) / nx.abs().max(nz.abs());
                    let Some(l) = self.d.fit(&turned[facing(nx, nz) as usize], floor(x + nx * d.min(open * 1.35 + far)), floor(z + nz * d.min(open * 1.35 + far)), 5., 1.9) else { continue };
                    let c = self.uneven(l.area) + far * 0.2 + self.r.next();
                    if c < best {
                        (best, found) = (c, Some(l));
                    }
                }
            }
        }
        for pass in 0..4 {
            if found.is_some() {
                break;
            }
            let mut l: Vec<(f64, usize, usize)> = vec![];
            for (s, o) in self.d.streets.iter().enumerate() {
                let own = self.kind[s].0;
                if own != i as i32 && own >= 0 && pass < 3 {
                    continue;
                }
                for (n, p) in o.iter().enumerate() {
                    let d = hypot(p[0] - x, p[1] - z);
                    if (pass == 3 || d < reach * 1.25) && d > open {
                        let d = if own < 0 { d + 9. } else { d };
                        l.push((if outside { -d } else { d } + self.d.g.w.n.hash(floor(p[0]), floor(p[1]), 1791) * 8., s, n));
                    }
                }
            }
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, s, n) in l {
                let (p, wide) = (self.d.streets[s][n], self.kind[s].1);
                for e in [1., -1.] {
                    found = self.beside(&turned, &p, e, wide, [2.6, 3.8, 5., 5.][pass]);
                    if found.is_some() {
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
        }
        let Some(l) = found else { return false };
        self.settle(l, w);
        true
    }
    fn settle(&mut self, mut l: Lot, w: Want) {
        let sight = match w {
            Public(c) => Some(c as i32),
            _ => None,
        };
        if let Some(c) = sight {
            self.sights.push([c, l.at[0], l.at[1], l.at[2]]);
        }
        l.scaly = match w {
            Shop(j) => [Job::Hewer, Job::Tender, Job::Keeper, Job::Kilner, Job::Echo].iter().position(|&q| q == j).map_or(0, |n| n as i32 + 1),
            Public(Civic::Baths) => 3,
            _ => 0,
        };
        let (x, z) = (l.at[0] as f64, l.at[2] as f64);
        let to = nearest(&self.d.road, x, z, 0.5);
        if let Some(to) = to {
            // the floor lies where a short way can reach it
            let far = hypot(to[0] - x, to[1] - z);
            let r = self.road_height(to[0], to[1], 2.).map_or(l.at[1] as f64, |q| q.1);
            let lim = 0.36 * (far - 1.5).max(0.) + 0.55;
            l.at[1] = l.at[1].clamp((r - lim).ceil() as i32, ((r + lim).floor() as i32).max((r - lim).ceil() as i32));
            self.steps.push([[x + 0.5, l.at[1] as f64 + 0.05, z + 0.5], [to[0], r, to[1]]]);
        }
        self.d.t.lots.push(l);
        if let Some(to) = to {
            self.d.walk(x + 0.5, z + 0.5, to[0], to[1]);
        }
    }
    /// Does a house stand inside the line that the wall takes?
    fn inside(&self, l: &Lot) -> bool {
        let s = &self.d.t.site;
        let far = |x: i32, z: i32| hypot((x - s.x) as f64, (z - s.z) as f64);
        let a = l.area;
        far(a[0], a[1]).max(far(a[2], a[1])).max(far(a[0], a[3])).max(far(a[2], a[3])) < s.radius + 8.
    }
    fn uneven(&mut self, a: [i32; 4]) -> f64 {
        let (mut lo, mut hi): (f64, f64) = (1e9, -1e9);
        for i in 0..9 {
            let h = self.d.h((a[0] + (a[2] - a[0]) * (i % 3) / 2) as f64, (a[1] + (a[3] - a[1]) * (i / 3) / 2) as f64);
            (lo, hi) = (lo.min(h), hi.max(h));
        }
        hi - lo
    }
    fn beside(&mut self, p: &[House; 4], s: &[f64; 4], e: f64, wide: f64, relief: f64) -> Option<Lot> {
        let (nx, nz) = (-s[3] * e, s[2] * e);
        let ax = nx.abs() > nz.abs();
        let p = &p[facing(nx, nz) as usize];
        let q = (wide + 1.6) / (if ax { nx } else { nz }).abs().max(0.72);
        for back in [0., 2., 4.] {
            let (x, z) = (floor(s[0] + if ax { nx.signum() * (q + back) } else { 0. }), floor(s[1] + if ax { 0. } else { nz.signum() * (q + back) }));
            if let Some(l) = self.d.fit(p, x, z, relief, 1.9).filter(|l| self.inside(l)) {
                return Some(l);
            }
        }
        None
    }
    fn farms(&mut self) {
        let farms: Vec<[i32; 4]> = self.d.t.lots.iter().filter(|l| l.p.job == Job::Farmer && l.p.rooms > 0).map(|l| l.area).collect();
        for a in farms {
            let (n, had) = (2 + self.r.index(2), self.d.fields.len());
            self.d.farm(a, n);
            for f in self.d.fields[had..].to_vec() {
                self.even_field(f);
            }
            // from the gate of every field a way leads to the road
            for f in self.d.fields[had..].to_vec() {
                let edge = (f[0]..=f[2]).map(|x| (x, f[3])).chain((f[1]..=f[3]).map(|z| (f[2], z)));
                let l: Vec<Cell> = edge.filter(|k| self.d.p.paint.get(k).is_some_and(|q| q[1] == PATH)).collect();
                let Some(&(gx, gz)) = l.get(l.len() / 2) else { continue };
                let (x, z) = (gx as f64 + 0.5, gz as f64 + 0.5);
                // the nearest road that can be reached without walking through a house, another field or water
                let areas: Vec<([i32; 4], f64)> = self.d.t.lots.iter().map(|l| (l.area, 1.2)).chain(self.d.fields.iter().filter(|o| **o != f).map(|o| (*o, 0.6))).chain([(f, -1.)]).collect();
                let roads = self.d.road.clone();
                let to = reach(&mut self.d, &areas, &roads, [x, z], 60.).map(|q| (q.0, None, q.1)).or_else(|| {
                    // or around one corner
                    let mut best: Option<(f64, Option<[f64; 2]>, [f64; 2])> = None;
                    for i in 0..48 {
                        let (d, a) = (6. + (i / 12) as f64 * 6., i as f64 * PI / 6.);
                        let q = [x + cos(a) * d, z + sin(a) * d];
                        if best.is_some_and(|b| b.0 < d) || !free(&mut self.d, &areas, [x, z], q) {
                            continue;
                        }
                        if let Some(o) = reach(&mut self.d, &areas, &roads, q, 50.) && best.is_none_or(|b| d + o.0 < b.0) {
                            best = Some((d + o.0, Some(q), o.1));
                        }
                    }
                    best
                });
                let Some((_, turn, to)) = to else {
                    self.no_field(f);
                    continue;
                };
                let (mut to, mut r) = (to, self.road_height(to[0], to[1], 2.).map_or(self.d.h(to[0], to[1]), |q| q.1));
                for q in turn.into_iter().chain([[x, z]]) {
                    let (h, lim) = (self.d.h(q[0], q[1]), 0.42 * hypot(to[0] - q[0], to[1] - q[1]) + 0.2);
                    let h = h.clamp(r - lim, r + lim);
                    self.steps.push([[q[0], h, q[1]], [to[0], r, to[1]]]);
                    self.d.walk(q[0], q[1], to[0], to[1]);
                    self.tracks.push((f, [q, to]));
                    (to, r) = (q, h);
                }
            }
        }
    }
    /// Leaves a field out again.
    fn no_field(&mut self, f: [i32; 4]) {
        self.d.fields.retain(|q| *q != f);
        self.d.p.paint.retain(|k, _| !within(&f, k.0 as f64 + 0.5, k.1 as f64 + 0.5, 0.));
        self.d.field_work.retain(|q| !within(&f, q[0] as f64 + 0.5, q[2] as f64 + 0.5, 0.));
    }
    /// Brings a field to a gentle slope, so that one can walk through its rows.
    fn even_field(&mut self, f: [i32; 4]) {
        let (cx, cz) = ((f[0] + f[2]) as f64 / 2., (f[1] + f[3]) as f64 / 2.);
        let (mut n, mut mean, mut gx, mut gz, mut xx, mut zz) = (0., 0., 0., 0., 0., 0.);
        for z in f[1]..=f[3] {
            for x in f[0]..=f[2] {
                let (h, u, v) = (self.d.at(x, z)[0], x as f64 - cx, z as f64 - cz);
                (n, mean, gx, gz, xx, zz) = (n + 1., mean + h, gx + h * u, gz + h * v, xx + u * u, zz + v * v);
            }
        }
        let (mean, gx, gz) = (mean / n, (gx / xx).clamp(-0.2, 0.2), (gz / zz).clamp(-0.2, 0.2));
        for z in f[1] - 5..=f[3] + 5 {
            for x in f[0] - 5..=f[2] + 5 {
                let [h, edge] = self.d.at(x, z);
                let (px, pz) = (x.clamp(f[0], f[2]), z.clamp(f[1], f[3]));
                let u = (hypot((x - px) as f64, (z - pz) as f64) - 1.).max(0.);
                let r = mean + gx * (px as f64 - cx) + gz * (pz as f64 - cz);
                let to = h.clamp(r - 0.45 * u - 0.1 * u * u, r + 0.5 * u + 0.12 * u * u);
                if (to - h).abs() < 0.04 || h < SEA as f64 + 0.9 || edge < 2.5 && to < h || self.d.t.lots.iter().any(|l| within(&l.area, x as f64, z as f64, 1.)) {
                    continue;
                }
                let from = self.d.p.level.get(&(x, z)).map_or(h as f32, |q| q[0]);
                self.d.land.insert((x, z), [to, edge]);
                self.d.p.level.insert((x, z), [from, to as f32]);
                self.d.p.grow(x, z);
            }
        }
    }
    /// Stalls around the market, with their backs to the houses. The green of a village has no room for them beside its middle.
    fn market(&mut self) {
        let (x, z, open) = (self.q[0].x, self.q[0].z, self.q[0].open);
        let n = [0, 0, 4, 7][self.tier as usize];
        let mut made = 0;
        let jobs = [Job::Merchant, Job::Farmer, Job::Farmer, Job::Fisher, Job::Florist, Job::Farmer, Job::Baker, Job::Farmer];
        let a0 = self.r.next() * 6.28;
        // around the edge first, then further in where the edge is steep or taken by roads
        for i in 0..200 {
            if made >= n {
                break;
            }
            let a = a0 + i as f64 * 2.4;
            let (nx, nz) = (cos(a), sin(a));
            let d = open - [5., 6., 7., 9., 11.][i / 40];
            if d < 6. {
                break;
            }
            let seed = self.seed();
            let p = self.a.stall(seed, jobs[made % 8]).turned(&self.d.g.w.facts, facing(nx, nz));
            let (px, pz) = (floor(x + nx * d), floor(z + nz * d));
            let area = [px + p.x0 - 1, pz + p.z0 - 1, px + p.x1 + 1, pz + p.z1 + 1];
            if self.d.t.lots.iter().any(|l| area[0] <= l.area[2] && area[2] >= l.area[0] && area[1] <= l.area[3] && area[3] >= l.area[1]) || self.uneven(area) > 2. {
                continue;
            }
            // on the square people walk around a stall, but where roads come in it would be in the way
            if self.d.streets.iter().any(|s| s.iter().any(|q| within(&area, q[0], q[1], 1.) && hypot(q[0] - x, q[1] - z) > open - 1.)) {
                continue;
            }
            let y = self.d.floor(px as f64, pz as f64);
            self.d.t.lots.push(Lot { p, scaly: 0, at: [px, y, pz], area });
            made += 1;
        }
    }
    fn wall(&mut self, s: &Site, level: i32) {
        let ways: Vec<[f64; 2]> = self.d.t.lots.iter().map(|l| [l.at[0] as f64 + 0.5, l.at[2] as f64 + 0.5]).collect();
        // the wall asks the first streets where they leave
        let mut o: Vec<usize> = self.gates.clone();
        o.extend((0..self.d.streets.len()).filter(|i| !self.gates.contains(i)));
        self.d.streets = o.iter().map(|&i| self.d.streets[i].clone()).collect();
        self.kind = o.iter().map(|&i| self.kind[i]).collect();
        self.high = o.iter().map(|&i| self.high[i].clone()).collect();
        let n = self.gates.len();
        self.gates = (0..n).collect();
        let mut ward = Ward::new(s, level);
        ward.outer = std::mem::take(&mut self.outer);
        if ward.plan(&mut self.d, n, &ways) {
            for f in self.d.fields.clone() {
                if ward.crosses(f) || self.tracks.iter().any(|t| t.0 == f && ward.cuts(t.1)) {
                    self.no_field(f);
                }
            }
            for q in ward.gatehouses(&mut self.d) {
                self.d.gateway(q);
            }
            ward.build(&mut self.d);
            self.d.t.ward = Some(ward);
        }
    }
    /// Colours the ground of squares and streets, and lays bridges where they cross water.
    fn paint(&mut self) {
        for q in &self.q {
            let (cx, cz, n) = (floor(q.x), floor(q.z), q.open as i32 + 2);
            for z in -n..=n {
                for x in -n..=n {
                    if hypot(x as f64, z as f64) < q.open + 1.2 * self.d.g.w.n.n2((cx + x) as f64 * 0.23, (cz + z) as f64 * 0.23) {
                        self.d.way(cx + x, cz + z);
                    }
                }
            }
        }
        let streets = std::mem::take(&mut self.d.streets);
        for (s, k) in streets.iter().zip(&self.kind) {
            let mut run: Vec<[f64; 4]> = vec![];
            for p in s {
                let o = self.d.at(floor(p[0]), floor(p[1]));
                if o[0] < SEA as f64 + 0.6 || o[1] < 0.6 {
                    run.push(*p);
                } else {
                    if run.len() > 1 {
                        self.bridges.push(std::mem::take(&mut run));
                    }
                    run.clear();
                    run.push(*p);
                    self.d.around(&[p[0], p[1]], k.1);
                    self.d.around(&[p[0] + p[2], p[1] + p[3]], k.1);
                }
            }
        }
        self.d.streets = streets;
        for (l, wide) in [(std::mem::take(&mut self.d.gateways), 1.9), (std::mem::take(&mut self.d.paths), 1.05)] {
            for p in &l {
                self.d.around(p, wide);
            }
            if wide < 1.5 {
                self.d.paths = l;
            }
        }
        for l in std::mem::take(&mut self.bridges) {
            self.bridge(&l);
        }
    }
    /// Planks on posts from bank to bank.
    fn bridge(&mut self, l: &[[f64; 4]]) {
        let (a, b) = (l[0], l[l.len() - 1]);
        let y = |s: &mut Self, p: [f64; 4]| {
            let h = s.d.floor(p[0], p[1]);
            h.max(SEA + 1)
        };
        let top = y(self, a).max(y(self, b)).max(SEA + 2);
        let floor_ = self.a.kit(1, Job::Villager).p.floor;
        let f = &self.d.g.w.facts;
        let deck = f.sh(floor_, S_CUBE);
        let mut done: HashMap<Cell, bool> = HashMap::new();
        for (i, p) in l.iter().enumerate() {
            for k in -5i32..=5 {
                let o = k as f64 * 0.5;
                for along in [0., 0.7, 1.4] {
                    let c = (floor(p[0] - p[3] * o + p[2] * along), floor(p[1] + p[2] * o + p[3] * along));
                    let rail = k.abs() >= 5;
                    let e = done.entry(c).or_insert(true);
                    *e &= rail;
                }
            }
            let _ = i;
        }
        let mut cells: Vec<(Cell, bool)> = done.into_iter().collect();
        cells.sort();
        for ((x, z), rail) in cells {
            self.d.p.add(x, top - 1, z, deck, 0);
            for h in 0..3 {
                self.d.p.add(x, top + h, z, if h == 0 && rail { sh(LOG_OAK, S_FENCE) } else { AIR }, 0);
            }
            if rail && (x * 7 + z * 3) % 11 == 0 {
                self.d.p.add(x, top + 1, z, LANTERN, 0);
                for h in 2..9 {
                    self.d.p.add(x, top - h, z, LOG_OAK, 0);
                }
            }
        }
    }
    fn stamp(&mut self) {
        for i in 0..self.d.t.lots.len() {
            let l = &self.d.t.lots[i];
            let [x, y, z] = l.at;
            self.d.g.stamp(&mut self.d.p, &l.p.b, x, y, z, 0);
            self.d.t.smoke.extend(l.p.smoke.iter().map(|q| [(x + q[0]) as f64 + 0.5, (y + q[1]) as f64 + 0.8, (z + q[2]) as f64 + 0.5]));
        }
    }
    /// Everybody gets a bed, a place of work that nobody else has, and a face.
    fn residents(&mut self) {
        let lots = std::mem::take(&mut self.d.t.lots);
        let own = |o: &Lot, q: [i32; 4]| [o.at[0] + q[0], o.at[1] + q[1], o.at[2] + q[2], q[3]];
        let mut stalls: Vec<(Job, [i32; 4])> = lots.iter().filter(|l| l.p.beds.is_empty()).filter_map(|l| Some((l.p.job, own(l, l.p.work?)))).collect();
        let mut fields: Vec<(Job, [i32; 4])> = std::mem::take(&mut self.d.field_work).into_iter().map(|q| (Job::Farmer, q)).collect();
        // whoever has nothing of their own to do at home takes the stall or the field that is closest
        let closest = |l: &mut Vec<(Job, [i32; 4])>, at: [i32; 3], far: i32| -> Option<(Job, [i32; 4])> {
            let d = |q: &[i32; 4]| (q[0] - at[0]).abs().max((q[2] - at[2]).abs()) + 5 * (q[1] - at[1]).abs();
            let i = (0..l.len()).min_by_key(|&i| d(&l[i].1))?;
            (d(&l[i].1) < far).then(|| l.remove(i))
        };
        let mut posts: Vec<(Job, [i32; 4])> = self.d.t.ward.as_ref().map_or(vec![], |w| w.posts.iter().map(|q| (Job::Guard, *q)).collect());
        let mut taken = std::collections::HashSet::new();
        for l in &lots {
            for (i, b) in l.p.beds.iter().enumerate() {
                let mut j = l.p.folk[i];
                let mut work = l.p.posts.get(i).copied().filter(|q| q[1] > -9).map(|q| own(l, q));
                if j == Job::Villager && l.p.job == Job::Villager {
                    if let Some((job, q)) = closest(&mut stalls, l.at, 110).or_else(|| closest(&mut fields, l.at, 70)) {
                        (j, work) = (job, Some(q));
                    }
                } else if j == Job::Farmer && i > 0 && let Some((_, q)) = closest(&mut fields, l.at, 70) {
                    work = Some(q);
                } else if j == Job::Guard && l.p.job == Job::Guard && i > 0 && let Some((_, q)) = closest(&mut posts, l.at, 110) {
                    work = Some(q);
                }
                // the watch that has no post walks along the wall
                let work = work.filter(|q| taken.insert(*q)).unwrap_or([l.at[0], -1, l.at[2], 0]);
                let face = self.r.index(1 << 20) | if i == 0 { l.scaly << 20 } else { 0 };
                self.d.p.folk.push([l.at[0] + b[0], l.at[1] + b[1], l.at[2] + b[2], work[0], work[1], work[2], work[3], j as i32, face]);
            }
        }
        self.d.t.mixed = lots.iter().any(|l| l.scaly > 0);
        self.d.t.lots = lots;
        for q in 0..self.q.len() {
            let (x, z, open) = (self.q[q].x, self.q[q].z, self.q[q].open);
            for i in 0..12 {
                let a = i as f64 * 2.4;
                let d = 5.5 + self.r.next() * (open - 6.5).max(0.5);
                let (x, z) = (x + cos(a) * d, z + sin(a) * d);
                if !self.d.t.lots.iter().any(|l| within(&l.area, x, z, 0.)) && self.d.at(floor(x), floor(z))[1] > 1. {
                    let y = self.d.h(x, z);
                    self.d.t.spots.push([x, y, z]);
                }
            }
        }
        let doors: Vec<[f64; 3]> = self.d.t.lots.iter().filter(|l| !l.p.beds.is_empty()).map(|l| [l.at[0] as f64 + 0.5, l.at[1] as f64, l.at[2] as f64 + 0.5]).collect();
        self.d.t.spots.extend(doors);
    }
    fn count(&mut self) {
        let done = || self.d.t.lots.iter().filter(|l| l.p.rooms > 0 && l.p.sound);
        let r = Realm { buildings: done().count() as i32, rooms: done().map(|l| l.p.rooms).sum(), quarters: self.q.iter().map(|q| [q.name, floor(q.x), floor(q.z)]).collect(), sights: std::mem::take(&mut self.sights) };
        self.d.t.realm = Some(r);
    }
}

/// Heights of points two blocks apart: close to their own, but never steeper than people like to walk. Pinned ones stay.
pub(super) fn smooth(own: &[f64], pin: &[bool]) -> Vec<f64> {
    let n = own.len();
    let mut h = own.to_vec();
    for _ in 0..50 {
        for i in 0..n {
            if !pin[i] {
                let (a, b) = (h[i.max(1) - 1], h[(i + 1).min(n - 1)]);
                h[i] = own[i] * 0.12 + (a + b) * 0.44;
            }
        }
    }
    ease(&mut h, pin, 4);
    h
}

/// Takes what is too steep to walk out of a line of heights.
pub(super) fn ease(h: &mut [f64], pin: &[bool], times: i32) {
    let n = h.len();
    for _ in 0..times {
        for i in (1..n).chain((1..n).rev()) {
            let (a, b) = (h[i - 1], h[i]);
            let too = (b - a).abs() - 0.8;
            if too > 0. {
                let s = too * (b - a).signum();
                match (pin[i - 1], pin[i]) {
                    (false, true) => h[i - 1] += s,
                    (true, false) => h[i] -= s,
                    (false, false) => (h[i - 1], h[i]) = (a + s / 2., b - s / 2.),
                    _ => (),
                }
            }
        }
    }
}

/// Can one walk straight from a point to another, past these areas and without getting wet?
fn free(d: &mut Draft, areas: &[([i32; 4], f64)], a: [f64; 2], b: [f64; 2]) -> bool {
    let k = (hypot(b[0] - a[0], b[1] - a[1]) as i32).max(1);
    (1..=k).all(|i| {
        let t = i as f64 / k as f64;
        let (x, z) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
        !areas.iter().any(|(q, m)| within(q, x, z, *m)) && {
            let o = d.at(floor(x), floor(z));
            o[0] > SEA as f64 + 0.8 && o[1] > 1.5
        }
    })
}
/// The nearest point of a road that lies open from here, and how far it is.
fn reach(d: &mut Draft, areas: &[([i32; 4], f64)], roads: &[[f64; 2]], from: [f64; 2], most: f64) -> Option<(f64, [f64; 2])> {
    let far = |q: &[f64; 2]| hypot(q[0] - from[0], q[1] - from[1]);
    let mut l: Vec<[f64; 2]> = roads.iter().copied().filter(|q| far(q) < most).collect();
    l.sort_by(|a, b| far(a).total_cmp(&far(b)));
    l.into_iter().find(|q| free(d, areas, from, *q)).map(|q| (far(&q), q))
}

/// Points along a line, two blocks from each other, with their direction.
pub(super) fn even(l: &[[f64; 2]]) -> Vec<[f64; 4]> {
    let mut o = vec![];
    let mut left = 0.;
    for w in l.windows(2) {
        let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let len = hypot(dx, dz);
        if len < 1e-6 {
            continue;
        }
        while left < len {
            o.push([w[0][0] + dx * left / len, w[0][1] + dz * left / len, dx / len, dz / len]);
            left += 2.;
        }
        left -= len;
    }
    o
}
