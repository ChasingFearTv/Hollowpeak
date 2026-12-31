//! Settlements that came to an end. Each is laid out and built whole, as large as a village, and then one thing happens to it: the low
//! streets sink into the water, the bell tower falls across the square, or the forest comes through the wall.
use super::lib::*;
use super::region::{FALLEN, VILLAGE, dress};
use crate::build::facts::{Facts, at, sh};
use crate::build::ids::*;
use crate::build::plan::{About, Gen, Plan, Spot};
use crate::build::sites::Site;
use crate::build::town::Lot;
use crate::ecology::Kind as Wood;
use crate::exact::{cos, hypot, sin};
use crate::gen_rng::Rng;
use crate::grove::{Put, Tree};
use crate::land::{clamp, lerp};
use crate::world::{Cell, World};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::f64::consts::PI;
use std::sync::Arc;

pub const QUAY: i32 = 0;
pub const BELLFALL: i32 = 1;
pub const BRIAR: i32 = 2;
/// Names of the events as targets.json has them.
pub const EVENTS: [&str; 3] = ["Drowned Quay", "Bellfall", "Briar Crown"];

/// What the game knows about a ruin.
pub struct Ruin {
    pub site: Arc<Site>,
    /// Finished buildings of the town as it once was, those one can still walk into, and the rooms of these.
    pub planned: i32,
    pub buildings: i32,
    pub rooms: i32,
    /// Where the chest stands that is worth the way, and the pages that tell of it.
    pub prize: [i32; 3],
    pub book: [i32; 3],
    /// Where the way through the ruin begins, for tests.
    pub start: [i32; 3],
}
impl Ruin {
    pub fn numbers(&self, o: &mut Vec<f64>) {
        let s = &self.site;
        o.extend([s.x, s.y, s.z, s.seed, s.folk, s.size, s.radius as i32, self.buildings, self.rooms].map(f64::from));
        o.extend(self.prize.map(f64::from));
        o.extend(self.start.map(f64::from));
        o.extend(self.book.map(f64::from));
    }
}

type P3 = [i32; 3];
const SIDES: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];
fn floor(v: f64) -> i32 {
    v.floor() as i32
}
/// 0 before a, 1 behind b, smooth between.
fn ramp(a: f64, b: f64, v: f64) -> f64 {
    let t = clamp((v - a) / (b - a), 0., 1.);
    t * t * (3. - 2. * t)
}

/// A building of the old town.
struct Home {
    at: P3,
    area: [i32; 4],
    /// Highest cell, rooms (0 for things on the square) and how badly it is hurt, 0 to 1.
    top: i32,
    rooms: i32,
    hurt: f64,
    /// The destination: nothing falls here but dust.
    kept: bool,
    second: bool,
}
struct Wreck<'a> {
    w: &'a World,
    f: &'a Facts,
    s: Site,
    p: Plan,
    /// The blocks as they stand now, in an order that is always the same.
    now: BTreeMap<P3, i32>,
    /// Rounded ground, which stays.
    soft: Vec<[i32; 5]>,
    /// Height of the land by column.
    land: HashMap<Spot, f64>,
    homes: Vec<Home>,
    streets: Vec<Vec<[f64; 4]>>,
    /// Radius of the open place, and its floor.
    open: f64,
    y: i32,
    r: Rng,
    /// Ground that no rubble may hide.
    keep: HashSet<Spot>,
    /// The way that leads to the prize, which time spares.
    way: HashSet<Spot>,
    book: P3,
}

impl Gen<'_> {
    pub fn ruined(&mut self, k: Cell) -> Option<Plan> {
        let s = self.w.ruin(self.m, k)?;
        // where the land does not allow what should have happened, something else did
        (0..6).find_map(|i| {
            let mut s = (*s).clone();
            s.seed = s.seed.wrapping_add(i / 3 * 7919);
            s.size = (s.size + i) % 3;
            s.folk = FALLEN[s.size as usize];
            s.style = dress(s.folk);
            self.ended(k, Arc::new(s))
        })
    }
    fn ended(&mut self, k: Cell, s: Arc<Site>) -> Option<Plan> {
        let event = s.size;
        // the town as it was
        let mut old = (*s).clone();
        old.size = VILLAGE;
        let w = self.w;
        let end = w.lost(self.m, k).and_then(|l| (!l.line.points.is_empty()).then(|| l.line.points.iter().rev().take(26).map(|p| [p[0], p[1]]).collect()));
        let mut l = self.lay_out(old.clone(), 0., 0);
        l.ends = end.into_iter().collect();
        l.once(if event == BRIAR { 1 } else { i32::from(w.n.hash(s.x, s.z, 1753) < 0.6) });
        let sound = |l: &Lot| l.p.rooms > 0 && l.p.sound;
        let planned = l.d.t.lots.iter().filter(|l| sound(l)).count() as i32;
        if (planned as usize) < super::region::COUNT[VILLAGE as usize][0] {
            return None;
        }
        let (streets, open) = (std::mem::take(&mut l.d.streets), l.q[0].open);
        let y = l.d.t.y + 1;
        let (p, t) = (l.d.p, l.d.t);
        let great = t.realm.as_ref().and_then(|r| r.sights.iter().find(|q| q[0] == super::civic::Civic::Second as i32).map(|q| [q[1], q[2], q[3]]));
        let mut o = Wreck { w, f: &w.facts, s: old, p, now: BTreeMap::new(), soft: vec![], land: HashMap::new(), homes: vec![], streets, open, y, r: Rng::of(s.seed.wrapping_mul(13).wrapping_add(3)), keep: HashSet::new(), way: HashSet::new(), book: [0; 3] };
        o.open_up(self, &t.lots, great);
        let (start, prize) = match event {
            QUAY => o.quay()?,
            BELLFALL => o.bellfall()?,
            _ => o.briar()?,
        };
        o.ways();
        o.finish(event, prize);
        // one has to be able to come in from outside, and to get to the pages
        let all = o.reach(start);
        let out = |c: &P3| hypot((c[0] - o.s.x) as f64, (c[2] - o.s.z) as f64) > o.s.radius + 24.;
        let beside = |c: P3| SIDES.iter().any(|d| (-1..=1).any(|y| all.contains_key(&[c[0] + d[0], c[1] + y, c[2] + d[1]])));
        if !all.keys().any(out) || !beside(o.book) || !beside(prize) {
            return None;
        }
        o.pack();
        let alive = || o.homes.iter().filter(|h| h.rooms > 0 && (h.kept || h.hurt < 0.5));
        let ruin = Ruin { planned, buildings: alive().count() as i32, rooms: alive().map(|h| h.rooms).sum(), prize, book: o.book, start, site: s };
        o.p.about = About::Ruin(ruin);
        Some(o.p)
    }
}

impl Wreck<'_> {
    /// Takes the plan of the town apart into blocks one can ask for.
    fn open_up(&mut self, g: &mut Gen, lots: &[Lot], great: Option<P3>) {
        for c in std::mem::take(&mut self.p.cells) {
            let k = [c[0], c[1], c[2]];
            if c[4] != 0 {
                self.soft.push(c);
                continue;
            }
            // small things give way to what is there
            let small = matches!(self.f.k(c[3]), K_LEAF | K_PLANT | K_TRUNK) || self.f.hangs(c[3]);
            if small && self.now.get(&k).is_some_and(|&v| !matches!(self.f.k(v), K_AIR | K_LEAF | K_PLANT)) {
                continue;
            }
            self.now.insert(k, c[3]);
        }
        for l in lots {
            let top = self.now.range([l.area[0], 0, 0]..=[l.area[2], i32::MAX, i32::MAX]).filter(|(k, v)| k[2] >= l.area[1] && k[2] <= l.area[3] && **v != AIR).map(|(k, _)| k[1]).max().unwrap_or(l.at[1]);
            self.homes.push(Home { at: l.at, area: l.area, top, rooms: if l.p.sound { l.p.rooms } else { 0 }, hurt: 0., kept: false, second: great == Some(l.at) });
        }
        let n = self.s.radius as i32 + 52;
        for z in -n..=n {
            for x in -n..=n {
                let q = (self.s.x + x, self.s.z + z);
                let h = self.p.level.get(&q).map_or_else(|| g.column(q.0 as f64 + 0.5, q.1 as f64 + 0.5).h, |l| l[1] as f64);
                self.land.insert(q, h);
            }
        }
        for s in &self.streets {
            for p in s {
                for e in [-1., 0., 1.] {
                    self.keep.insert((floor(p[0] - p[3] * e), floor(p[1] + p[2] * e)));
                }
            }
        }
    }
    fn h(&self, x: i32, z: i32) -> f64 {
        self.land.get(&(x, z)).copied().unwrap_or(0.)
    }
    /// The lowest free cell over the land.
    fn ground(&self, x: i32, z: i32) -> i32 {
        floor(self.h(x, z) + 0.5)
    }
    fn get(&self, c: P3) -> i32 {
        self.now.get(&c).copied().unwrap_or(AIR)
    }
    fn put(&mut self, x: i32, y: i32, z: i32, v: i32) {
        let v = if (LIB0..IDS).contains(&v) { self.f.sh(v, 0) } else { v };
        self.now.insert([x, y, z], v);
    }
    /// Brings the land to a height.
    fn sink(&mut self, q: Spot, to: f64) {
        let h = self.h(q.0, q.1);
        if (to - h).abs() < 0.03 {
            return;
        }
        let from = self.p.level.get(&q).map_or(h as f32, |l| l[0]);
        self.p.level.insert(q, [from, to as f32]);
        self.p.grow(q.0, q.1);
        self.land.insert(q, to);
        if let Some(c) = self.p.paint.get_mut(&q) {
            c[0] = floor(to - 0.5);
        }
    }
    fn noise(&self, x: i32, y: i32, z: i32, k: f64) -> f64 {
        self.w.n.n2(x as f64 * k + y as f64 * 0.31, z as f64 * k - y as f64 * 0.17)
    }
    fn wall(&self) -> [i32; 3] {
        match self.s.folk {
            super::region::ASHENVEIL => [GOTHIC_ASHLAR, CRUMBLING_MASONRY, BR_SLATE],
            super::region::BLACKHARBOR => [HEWN_LIMESTONE, CRUMBLING_MASONRY, COBBLE],
            _ => [MOSSBOUND_RUINS, CRUMBLING_MASONRY, COBBLE],
        }
    }

    // ------------------------------------------------------------ the three ends
    /// The side towards the water sinks. Houses go down with their streets; one stands on its own rock, and a walk on posts leads there.
    fn quay(&mut self) -> Option<(P3, P3)> {
        let (cx, cz) = (self.s.x, self.s.z);
        // where the water is
        let (mut ax, mut az) = (0., 0.);
        for i in 0..32 {
            let a = i as f64 * PI / 16.;
            for d in [30., 50., 74., 96.] {
                let h = self.h(cx + floor(cos(a) * d), cz + floor(sin(a) * d));
                let k = clamp(SEA as f64 + 12. - h, 0., 14.);
                ax += cos(a) * k;
                az += sin(a) * k;
            }
        }
        let l = hypot(ax, az).max(1e-6);
        let (ux, uz) = (ax / l, az / l);
        let along = |x: i32, z: i32| (x - cx) as f64 * ux + (z - cz) as f64 * uz;
        // the house that stays: far out, but not at the rim
        let far = (0..self.homes.len()).filter(|&i| self.homes[i].rooms > 0).max_by(|&a, &b| {
            let v = |i: usize| {
                let h = &self.homes[i];
                let u = along(h.at[0], h.at[2]);
                u.min(52.) + if h.second { 14. } else { 0. } + h.rooms.min(5) as f64 * 2.
            };
            v(a).total_cmp(&v(b))
        })?;
        if along(self.homes[far].at[0], self.homes[far].at[2]) < 24. {
            return None;
        }
        self.homes[far].kept = true;
        let (rock, deck) = (self.homes[far].area, SEA + 2);
        let from = self.open * 0.55;
        let far_out = self.s.radius - 4.;
        // the higher the town, the longer the way down, so that one can still walk it
        let long = clamp((self.y - SEA + 3) as f64 * 2.4, 22., 40.);
        let sunk = |s: &Self, x: i32, z: i32| {
            let u = along(x, z) + 5. * s.noise(x, 0, z, 0.07);
            // the new water ends in the land, not at a line
            let d = hypot((x - cx) as f64, (z - cz) as f64) + 12. * s.noise(x, 4, z, 0.045) + 4. * s.noise(x, 6, z, 0.13);
            let k = ramp(from, from + long, u) * (1. - ramp(far_out, far_out + 34., d));
            let h = s.h(x, z);
            lerp(h, h.min(SEA as f64 - 3.2 + 0.8 * s.noise(x, 9, z, 0.11)), k)
        };
        let off = |a: [i32; 4], x: i32, z: i32| hypot((a[0] - x).max(x - a[2]).max(0) as f64, (a[1] - z).max(z - a[3]).max(0) as f64);
        // every house by itself, so that none breaks
        let mut inside: HashMap<Spot, f64> = HashMap::new();
        for i in 0..self.homes.len() {
            let (at, a, kept) = (self.homes[i].at, self.homes[i].area, self.homes[i].kept);
            let floor_ = if kept { deck } else { at[1] + floor(sunk(self, at[0], at[2]) - self.h(at[0], at[2]) + 0.5).min(0) };
            let dy = floor_ - at[1];
            if dy != 0 {
                self.shift(a, dy);
            }
            if dy != 0 || kept {
                self.homes[i].at[1] += dy;
                self.homes[i].top += dy;
                for x in a[0]..=a[2] {
                    for z in a[1]..=a[3] {
                        self.p.foot.remove(&(x, z));
                        inside.insert((x, z), floor_ as f64 + if kept { 0. } else { -0.02 });
                    }
                }
            }
            self.homes[i].hurt = if kept { 0. } else if dy < -1 { 0.35 + 0.4 * self.r.next() } else { 0.1 + 0.3 * self.r.next() };
        }
        let all: Vec<Spot> = { let mut l: Vec<Spot> = self.land.keys().copied().collect(); l.sort(); l };
        for q in all {
            let to = match inside.get(&q) {
                Some(&h) => h,
                None => lerp((deck as f64 - 0.02).max(sunk(self, q.0, q.1)), sunk(self, q.0, q.1), ramp(1., 5., off(rock, q.0, q.1))),
            };
            if self.p.foot.contains(&q) {
                continue;
            }
            self.sink(q, to);
            if to < SEA as f64 - 0.2 && hypot((q.0 - cx) as f64, (q.1 - cz) as f64) < self.s.radius + 50. {
                self.p.flood.insert(q);
            }
        }
        // whatever else was in the way of the water: walls, lamps and bridges have lost their ground
        self.prune();
        // the walk
        let door = self.door(far)?;
        // from the open side of the square, not from the monument in its middle
        let mut found = None;
        for q in [self.open - 3., 3. - self.open, -self.open - 9., -self.open - 22., -self.open - 36.] {
            let c = (cx + floor(ux * q), cz + floor(uz * q));
            let Some(c) = self.stand(c, self.ground(c.0, c.1)) else { continue };
            let start = (c[0], c[2]);
            // on the square, not on the shore below it
            if self.h(start.0, start.1) < self.y as f64 - 2.5 {
                continue;
            }
            let Some(l) = self.path(start, (door[0], door[2])) else { continue };
            // no step on the way down is higher than half a block
            let mut t: Vec<f64> = l.iter().map(|q| self.h(q.0, q.1).max(deck as f64 - 0.02)).collect();
            for i in 1..t.len() {
                t[i] = t[i].min(t[i - 1] + 0.5);
            }
            for i in (1..t.len()).rev() {
                t[i - 1] = t[i - 1].min(t[i] + 0.5);
            }
            // where it begins it must not be a pit
            if t[0] > self.h(start.0, start.1) - 0.4 {
                found = Some((start, l, t));
                break;
            }
        }
        let (start, l, t) = found?;
        for (q, t) in l.iter().zip(&t) {
            for c in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (q.0 + i, q.1 + j))) {
                if self.h(c.0, c.1) > deck as f64 && self.h(c.0, c.1) > *t {
                    self.sink(c, *t);
                }
                self.keep.insert(c);
                self.way.insert(c);
                // what stood here stood on the old ground: steps, lamps, stones of a yard
                if !self.homes.iter().any(|h| h.rooms > 0 && c.0 >= h.area[0] && c.0 <= h.area[2] && c.1 >= h.area[1] && c.1 <= h.area[3]) {
                    let g = self.ground(c.0, c.1).max(deck);
                    for y in g..g + 4 {
                        self.now.insert([c.0, y, c.1], AIR);
                    }
                    if self.now.get(&[c.0, g - 1, c.1]).is_some_and(|&v| !self.f.full(v)) {
                        self.put(c.0, g - 1, c.1, COBBLE);
                    }
                }
            }
        }
        let planks = sh(P_OAK, 0);
        let mut deckway: HashSet<Spot> = HashSet::new();
        for (i, q) in l.iter().enumerate() {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let c = (q.0 + dx, q.1 + dz);
                    let on = self.homes.iter().any(|h| h.rooms > 0 && c.0 >= h.area[0] && c.0 <= h.area[2] && c.1 >= h.area[1] && c.1 <= h.area[3]);
                    if self.h(c.0, c.1) < deck as f64 - 0.3 && (!on || dx == 0 && dz == 0) {
                        deckway.insert(c);
                        // a plank is missing here and there, never in the middle
                        if dx != 0 && dz != 0 && self.r.next() < 0.1 {
                            continue;
                        }
                        self.put(c.0, deck - 1, c.1, planks);
                        for y in 0..3 {
                            self.put(c.0, deck + y, c.1, AIR);
                        }
                    }
                }
            }
            if i % 4 == 0 && self.h(q.0, q.1) < deck as f64 - 0.3 {
                for s in [(-1, -1), (1, 1)] {
                    let c = (q.0 + s.0, q.1 + s.1);
                    let mut y = deck - 2;
                    while y > self.ground(c.0, c.1) - 2 && y > deck - 14 {
                        self.put(c.0, y, c.1, LOG_OAK);
                        y -= 1;
                    }
                }
            }
        }
        // what is left of the rail
        let mut rim: Vec<Spot> = deckway.iter().copied().collect();
        rim.sort();
        for c in rim {
            let open = SIDES.iter().filter(|d| !deckway.contains(&(c.0 + d[0], c.1 + d[1])) && self.h(c.0 + d[0], c.1 + d[1]) < deck as f64 - 1.).count();
            let mid = l.contains(&c);
            if open > 0 && !mid && self.get([c.0, deck - 1, c.1]) == planks && self.noise(c.0, 3, c.1, 0.3) > -0.1 && !l.iter().any(|q| (q.0 - c.0).abs() + (q.1 - c.1).abs() == 0) {
                self.put(c.0, deck, c.1, sh(LOG_OAK, S_FENCE));
            }
        }
        self.break_up();
        let start = self.stand(start, self.ground(start.0, start.1))?;
        let prize = self.end_of(start, far)?;
        Some((start, prize))
    }

    /// The tower at the rim of the square breaks and lies across it. An arcade in the middle bears it, and lets people through.
    fn bellfall(&mut self) -> Option<(P3, P3)> {
        let (cx, cz) = (self.s.x, self.s.z);
        let n = self.open as i32;
        let y = self.y;
        let foot = |t: i32, u: i32, v: i32| match t {
            0 => (cx + u, cz + v),
            1 => (cx - v, cz + u),
            2 => (cx - u, cz - v),
            _ => (cx + v, cz - u),
        };
        // the side where the stump takes the least room from others
        let stump = [n - 1, n + 7];
        let cost = |s: &Self, t: i32| -> i32 {
            let mut o = 0;
            for h in s.homes.iter().filter(|h| h.rooms > 0) {
                let hit = (stump[0] - 1..=stump[1] + 1).step_by(2).any(|u| (-5..=5).any(|v| { let c = foot(t, u, v); c.0 >= h.area[0] && c.0 <= h.area[2] && c.1 >= h.area[1] && c.1 <= h.area[3] }));
                o += if hit { 100 + h.rooms } else { 0 };
            }
            for q in s.streets.iter().flatten() {
                o += i32::from((stump[0]..=stump[1]).step_by(2).any(|u| { let c = foot(t, u, 0); (c.0 - floor(q[0])).abs().max((c.1 - floor(q[1])).abs()) < 5 }));
            }
            o + ((s.h(foot(t, n + 3, 0).0, foot(t, n + 3, 0).1) - y as f64).abs() * 6.) as i32
        };
        let t = (0..4).min_by_key(|&t| cost(self, t)).unwrap();
        let low = -(n + 3);
        // what the tower fell on, and where it stood
        for i in 0..self.homes.len() {
            let a = self.homes[i].area;
            let within = |c: Spot, m: i32| c.0 >= a[0] - m && c.0 <= a[2] + m && c.1 >= a[1] - m && c.1 <= a[3] + m;
            let under = (stump[0] - 1..=stump[1] + 1).any(|u| (-5..=5).any(|v| within(foot(t, u, v), 0)));
            let hit = (low - 6..stump[0]).any(|u| (-3..=3).any(|v| within(foot(t, u, v), 0)));
            if under || hit && self.homes[i].rooms == 0 {
                self.raze(a);
                self.homes[i].rooms = 0;
                self.homes[i].hurt = 1.;
            } else {
                self.homes[i].hurt = if hit { 0.75 } else { 0.08 + 0.5 * self.r.next() };
            }
        }
        self.break_up();
        let [wall, broken, base] = self.wall();
        let mut lay: Vec<(i32, i32, i32, i32)> = vec![];
        let ragged = |s: &Self, u: i32, v: i32, h: i32| s.noise(u + cx, h, v + cz, 0.31);
        // the stump: nine by nine, open where the shaft broke off
        for u in stump[0]..=stump[1] {
            for v in -4i32..=4 {
                let c = foot(t, u, v);
                let rim = u == stump[0] || u == stump[1] || v.abs() == 4;
                let mut q = y - 1;
                lay.push((c.0, q, c.1, base));
                while q > self.ground(c.0, c.1) - 2 && q > y - 9 {
                    q -= 1;
                    lay.push((c.0, q, c.1, base));
                }
                let up = 6 + (3. * ragged(self, u, v, 0)).round() as i32 + (u - stump[0]) / 3;
                for h in 0..10 {
                    let gap = u == stump[0] && v.abs() <= 1 && h < 3;
                    let window = rim && !gap && u != stump[0] && (u == stump[0] + 4 || v == 0) && (h == 3 || h == 4);
                    lay.push((c.0, y + h, c.1, if rim && h < up && !gap && !window { if ragged(self, u, v, h) > 0.35 { broken } else { wall } } else { AIR }));
                }
                self.p.foot.insert(c);
            }
        }
        // the shaft on the ground: seven wide, a hollow way with a broken back
        for u in low..stump[0] {
            // it lies on the arcade in the middle and leaves the way under it free
            let arch = u.abs() <= 3;
            for v in -3i32..=3 {
                let c = foot(t, u, v);
                let g = self.ground(c.0, c.1);
                for h in g - y..0 {
                    lay.push((c.0, y + h, c.1, AIR));
                }
                for h in 0..7 {
                    let shell = v.abs() == 3 && h < 6 || h == 5 && v.abs() < 3;
                    let tip = u < low + 5 && ragged(self, u, v, h) > (u - low) as f64 * 0.25 - 0.5;
                    let hole = !arch && ragged(self, u, v, h) > 0.62;
                    let v_ = if arch { h == 5 } else { shell && !tip && !hole };
                    lay.push((c.0, y + h, c.1, if v_ { if ragged(self, u, v, h) > 0.3 { broken } else { wall } } else { AIR }));
                }
                lay.push((c.0, y - 1, c.1, broken));
            }
        }
        // the arcade
        for v in -9i32..=9 {
            for u in -3i32..=3 {
                let c = foot(t, u, v);
                let g = self.ground(c.0, c.1);
                let post = u.abs() == 3 && v.rem_euclid(3) == 0;
                for h in 0..4 {
                    lay.push((c.0, y + h, c.1, if post { base } else { AIR }));
                }
                if post {
                    for q in (g - 2).max(y - 8)..y {
                        lay.push((c.0, q, c.1, base));
                    }
                }
                lay.push((c.0, y - 1, c.1, base));
                let whole = v.abs() <= 4 || ragged(self, u, v, 4) < 0.35;
                if whole {
                    lay.push((c.0, y + 4, c.1, wall));
                }
                self.keep.insert(c);
                self.p.foot.insert(c);
            }
        }
        for (x, y, z, v) in lay {
            self.put(x, y, z, v);
        }
        // the bell lies where the top of the tower came down
        let b = foot(t, low + 7, 0);
        self.put(b.0, y, b.1, at(prop::BELL, 0, 0));
        // the same stones, less of them further away
        for u in low - 9..=stump[1] + 6 {
            for v in -13i32..=13 {
                let c = foot(t, u, v);
                if self.keep.contains(&c) || self.p.foot.contains(&c) || v.abs() < 4 && u >= low {
                    continue;
                }
                let d = (v.abs() - 3).max(low - u).max(u - stump[1]).max(0) as f64;
                let k = self.w.n.hash(c.0, c.1, 1754);
                if k < 0.34 * (1. - d / 11.) {
                    let g = self.ground(c.0, c.1);
                    if self.get([c.0, g, c.1]) != AIR {
                        continue;
                    }
                    let v = if k < 0.1 { wall } else { broken };
                    let v = if k > 0.2 { self.f.sh(v, S_SLAB) } else { v };
                    self.put(c.0, g, c.1, v);
                    if k < 0.03 && d < 4. {
                        self.put(c.0, g + 1, c.1, self.f.sh(broken, S_SLAB));
                    }
                }
            }
        }
        // the sexton kept what was left in the foot of the tower
        let p = foot(t, stump[1] - 1, -2);
        let s = foot(t, 0, 7);
        let start = self.stand(s, y)?;
        self.put(p.0, y, p.1, CHEST);
        for (v, what) in [(0, prop::TABLE), (2, prop::CANDLES)] {
            let c = foot(t, stump[1] - 1, v);
            self.put(c.0, y, c.1, at(what, 0, 0));
        }
        self.settle_dust();
        let prize = [p.0, y, p.1];
        self.reach(start).keys().any(|c| (c[0] - p.0).abs() + (c[2] - p.1).abs() == 1 && (c[1] - y).abs() < 2).then_some((start, prize))
    }

    /// The forest breaks the wall on one side and goes on into the town. It left the chapel standing, and lives in it.
    fn briar(&mut self) -> Option<(P3, P3)> {
        let (cx, cz) = (self.s.x, self.s.z);
        let to = self.homes.iter().position(|h| h.second && h.rooms > 0).or_else(|| (0..self.homes.len()).filter(|&i| self.homes[i].rooms > 0).max_by_key(|&i| self.homes[i].rooms))?;
        self.homes[to].kept = true;
        let c = self.homes[to].at;
        // it came from the side the chapel lies on
        let a = if hypot((c[0] - cx) as f64, (c[2] - cz) as f64) > 4. { crate::exact::atan2((c[2] - cz) as f64, (c[0] - cx) as f64) } else { self.r.next() * 2. * PI } + (self.r.next() - 0.5) * 0.8;
        let (ux, uz) = (cos(a), sin(a));
        let wild = |s: &Self, x: i32, z: i32| {
            let (dx, dz) = ((x - cx) as f64, (z - cz) as f64);
            let (u, v) = (dx * ux + dz * uz, (dz * ux - dx * uz).abs());
            clamp((u + 6. - v * 0.42) / 34. + 0.25 * s.noise(x, 0, z, 0.06), 0., 1.)
        };
        for i in 0..self.homes.len() {
            let at = self.homes[i].at;
            let k = wild(self, at[0], at[2]);
            self.homes[i].hurt = if self.homes[i].kept { 0.12 } else { clamp(0.08 + k * 0.85 + 0.2 * (self.r.next() - 0.5), 0.05, 0.92) };
        }
        // the breach
        let rim = self.s.radius - 24.;
        let gone: Vec<P3> = self
            .now
            .keys()
            .filter(|k| {
                let (dx, dz) = ((k[0] - cx) as f64, (k[2] - cz) as f64);
                hypot(dx, dz) > rim && !self.homes.iter().any(|h| h.rooms > 0 && k[0] >= h.area[0] && k[0] <= h.area[2] && k[2] >= h.area[1] && k[2] <= h.area[3]) && {
                    let k_ = wild(self, k[0], k[2]);
                    k_ > 0.55 && (k[1] - self.ground(k[0], k[2])) as f64 > 5. * (0.85 - k_) + 1.5 * self.noise(k[0], 0, k[2], 0.2)
                }
            })
            .copied()
            .collect();
        for k in gone {
            self.now.insert(k, AIR);
        }
        self.break_up();
        let start = self.stand((cx, cz + self.open as i32 - 3), self.y)?;
        let prize = self.end_of(start, to)?;
        let free = self.reach(start);
        // the way to the chapel stays open
        let door = self.door(to)?;
        let trail: HashSet<Spot> = self.path((start[0], start[2]), (door[0], door[2])).unwrap_or_default().into_iter().flat_map(|q| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (q.0 + i, q.1 + j)))).collect();
        // trees
        let wood = match self.s.bio {
            7 | 8 | 29 => Wood::Pine,
            crate::cover::MARSH => Wood::Willow,
            crate::cover::ELDER => Wood::Giant,
            2 | 5 => Wood::Autumn,
            crate::cover::GLADE => Wood::Cherry,
            _ => Wood::Oak,
        };
        let bark = match wood {
            Wood::Pine => T_PINE,
            Wood::Cherry => T_CHERRY,
            _ => T_OAK,
        };
        let mut trees: Vec<Spot> = vec![];
        for n in 0..700 {
            if trees.len() >= 34 {
                break;
            }
            let (u, v) = (self.r.next() * (self.s.radius + 22.) - 4., (self.r.next() - 0.5) * 150.);
            let q = (cx + floor(ux * u - uz * v), cz + floor(uz * u + ux * v));
            if self.r.next() > wild(self, q.0, q.1) * 1.25 || trees.iter().any(|t| hypot((t.0 - q.0) as f64, (t.1 - q.1) as f64) < if n < 400 { 8. } else { 6. }) || trail.contains(&q) || self.h(q.0, q.1) < SEA as f64 + 0.8 {
                continue;
            }
            let ground = self.ground(q.0, q.1);
            // in yards, and through the floors of what fell in
            let near = self.homes.iter().any(|h| (h.kept || h.hurt < 0.55) && h.rooms > 0 && q.0 >= h.area[0] - 2 && q.0 <= h.area[2] + 2 && q.1 >= h.area[1] - 2 && q.1 <= h.area[3] + 2);
            let home = self.homes.iter().find(|h| h.rooms > 0 && q.0 >= h.area[0] && q.0 <= h.area[2] && q.1 >= h.area[1] && q.1 <= h.area[3]);
            let y = home.map_or(ground, |h| h.at[1]);
            if near || home.is_some() && (0..6).any(|k| self.get([q.0, y + k, q.1]) != AIR) {
                continue;
            }
            trees.push(q);
            let mut t = Tree::new(wood, q.0, y, q.1, (self.r.next() * 1e6) as i32);
            t.size(self.s.bio, 0., &self.w.n, 0, true);
            let mut leaves = Leaves { l: vec![] };
            t.grow(&mut leaves);
            for (c, v) in leaves.l {
                let old = self.get(c);
                if old == AIR || self.f.k(v) == K_TRUNK && matches!(self.f.k(old), K_LEAF | K_PLANT) {
                    // no branch may block what people walk on
                    if self.f.k(v) == K_LEAF && (free.contains_key(&c) || free.contains_key(&[c[0], c[1] - 1, c[2]])) {
                        continue;
                    }
                    self.now.insert(c, v);
                }
            }
            if home.is_some() {
                self.put(q.0, y - 1, q.1, bark);
            }
            // roots over the yards
            for k in 0..5 {
                let mut a = k as f64 * 1.2566 + self.r.next();
                let (mut x, mut z) = (q.0 as f64 + 0.5, q.1 as f64 + 0.5);
                for i in 0..5 + self.r.n(6) {
                    x += cos(a);
                    z += sin(a);
                    a += (self.r.next() - 0.5) * 0.9;
                    let c = (floor(x), floor(z));
                    let g = self.ground(c.0, c.1);
                    if trail.contains(&c) || self.p.foot.contains(&c) {
                        break;
                    }
                    let up = i < 2 && self.get([c.0, g, c.1]) == AIR;
                    self.put(c.0, g - 1, c.1, TANGLED_ROOTS);
                    if up {
                        self.put(c.0, g, c.1, self.f.sh(TANGLED_ROOTS, S_SLAB));
                    }
                }
            }
        }
        // the chapel: moss on the floor, flowers in the corners
        let h = &self.homes[to];
        let (a, y) = (h.area, h.at[1]);
        for x in a[0]..=a[2] {
            for z in a[1]..=a[3] {
                let k = self.w.n.hash(x, z, 1755);
                let c = [x, y - 1, z];
                if self.f.full(self.get(c)) && self.get([x, y, z]) == AIR && free.contains_key(&[x, y, z]) && self.noise(x, 5, z, 0.2) > -0.25 {
                    self.put(x, y - 1, z, FOREST_MOSS);
                    if k < 0.3 && [x, y, z] != prize {
                        self.put(x, y, z, [FERN, FL_WHITE, FL_BLUE, MOONBLOOM, FERN, TALLGRASS][(k * 20.) as usize % 6]);
                    }
                }
            }
        }
        // undergrowth on squares and streets
        let paint: Vec<Spot> = { let mut l: Vec<Spot> = self.p.paint.keys().copied().collect(); l.sort(); l };
        for q in paint {
            let k = wild(self, q.0, q.1);
            if self.w.n.hash(q.0, q.1, 1756) < k * 0.9 && !trail.contains(&q) {
                let g = self.ground(q.0, q.1);
                let v = [TALLGRASS, FERN, TALLGRASS, BERRY, FERN][(self.w.n.hash(q.0, q.1, 1757) * 5.) as usize % 5];
                self.p.paint.insert(q, [g - 1, 0, if self.w.n.hash(q.0, q.1, 1758) < 0.5 { v } else { 0 }, 0]);
            }
        }
        Some((start, prize))
    }

    // ------------------------------------------------------------ tools
    /// Moves everything over an area up or down.
    fn shift(&mut self, a: [i32; 4], dy: i32) {
        let l: Vec<(P3, i32)> = self.now.range([a[0], 0, 0]..=[a[2], i32::MAX, i32::MAX]).filter(|(k, _)| k[2] >= a[1] && k[2] <= a[3]).map(|(k, v)| (*k, *v)).collect();
        for (k, _) in &l {
            self.now.remove(k);
        }
        for (k, v) in l {
            self.now.insert([k[0], k[1] + dy, k[2]], v);
        }
    }
    fn raze(&mut self, a: [i32; 4]) {
        let l: Vec<P3> = self.now.range([a[0], 0, 0]..=[a[2], i32::MAX, i32::MAX]).filter(|(k, _)| k[2] >= a[1] && k[2] <= a[3]).map(|(k, _)| *k).collect();
        for k in l {
            self.now.remove(&k);
        }
        for x in a[0]..=a[2] {
            for z in a[1]..=a[3] {
                self.p.foot.remove(&(x, z));
            }
        }
    }
    /// Time and the event together: roofs fall in, walls crumble from the top, lights are out, and what has lost its hold comes down.
    fn break_up(&mut self) {
        let [_, broken, _] = self.wall();
        let mut fallen: Vec<Spot> = vec![];
        let keys: Vec<(P3, i32)> = self.now.iter().map(|(k, v)| (*k, *v)).collect();
        for (k, v) in keys {
            if v == AIR {
                continue;
            }
            let [x, y, z] = k;
            let home = self.homes.iter().find(|h| h.rooms > 0 && x >= h.area[0] && x <= h.area[2] && z >= h.area[1] && z <= h.area[3]);
            let light = matches!(v & 255, TORCH | LANTERN | LAMP) || matches!(v & 255, prop::LAMPPOST | prop::BRAZIER | prop::WALL_LAMP | prop::CANDLES);
            let glass = v & 255 == GLASS;
            let hash = self.w.n.hash(x * 3 + y, z * 5 - y, 1759);
            if light || v & 255 == DOOR || glass && hash < 0.7 {
                self.now.insert(k, AIR);
                continue;
            }
            let Some(h) = home else {
                // walls and gates of the town: teeth are missing
                if y - self.ground(x, z) > 2 && !self.way.contains(&(x, z)) && self.noise(x, y / 2, z, 0.12) > 0.42 {
                    self.now.insert(k, AIR);
                }
                continue;
            };
            let up = (y - h.at[1]) as f64;
            let tall = (h.top - h.at[1]).max(4) as f64;
            // a ragged line over which everything is gone
            let line = 1.6 + (tall + 1.) * (1.12 - h.hurt) + (0.6 + 3.4 * h.hurt) * self.noise(x, 0, z, 0.17);
            // and holes in roofs that stand
            let hole = up > 3.2 && self.noise(x, y, z, 0.24) > 0.82 - 0.62 * h.hurt;
            if up >= line.max(1.) || hole && h.hurt > 0.05 {
                self.now.insert(k, AIR);
                if hash < 0.09 && self.f.full(v) {
                    fallen.push((x, z));
                }
            } else if self.f.full(v) && hash < 0.05 + 0.13 * h.hurt && up > -1. && !h.kept && self.masonry(v) {
                self.put(x, y, z, broken);
            }
        }
        self.settle_dust();
        for (x, z) in fallen {
            // it lies where it came down, but never in a door
            let y = (1..14).map(|d| self.homes.iter().find(|h| x >= h.area[0] && x <= h.area[2] && z >= h.area[1] && z <= h.area[3]).map_or(0, |h| h.at[1]) + d - 1).find(|&y| self.get([x, y, z]) == AIR && self.f.full(self.get([x, y - 1, z])));
            let Some(y) = y else { continue };
            let walls = SIDES.iter().filter(|d| self.f.full(self.get([x + d[0], y, z + d[1]]))).count();
            if walls == 1 {
                self.put(x, y, z, self.f.sh(broken, S_SLAB));
            }
        }
    }
    fn masonry(&self, v: i32) -> bool {
        matches!(v & 255, COBBLE | BR_STONE | BR_MOSSY | BR_SLATE | BR_SAND) || lib_wall(what_of(v))
    }
    /// Cells without ground: what hangs in the air after the land has sunk.
    fn prune(&mut self) {
        let l: Vec<P3> = self.now.iter().filter(|(k, v)| **v != AIR && self.p.flood.contains(&(k[0], k[2])) && !self.homes.iter().any(|h| k[0] >= h.area[0] && k[0] <= h.area[2] && k[2] >= h.area[1] && k[2] <= h.area[3])).map(|(k, _)| *k).collect();
        for k in l {
            // stones of the wall stand in the water as far as they reach the ground, everything lighter is gone
            if self.masonry(self.get(k)) && k[1] < SEA + 3 {
                let g = self.ground(k[0], k[2]);
                for y in g - 1..k[1] {
                    if self.get([k[0], y, k[2]]) == AIR {
                        self.put(k[0], y, k[2], COBBLE);
                    }
                }
            } else {
                self.now.insert(k, AIR);
            }
        }
    }
    /// Everything that is not joined to the ground comes down, and small things need something under or behind them.
    fn settle_dust(&mut self) {
        let mut held: HashSet<P3> = HashSet::new();
        let mut todo: VecDeque<P3> = VecDeque::new();
        let firm = |f: &Facts, v: i32| v != AIR && !matches!(f.k(v), K_PLANT | K_LEAF) && !f.hangs(v) && !(f.k(v) == K_FIX);
        for (k, v) in &self.now {
            if firm(self.f, *v) && k[1] <= self.ground(k[0], k[2]) {
                held.insert(*k);
                todo.push_back(*k);
            }
        }
        while let Some([x, y, z]) = todo.pop_front() {
            for q in [[x - 1, y, z], [x + 1, y, z], [x, y - 1, z], [x, y + 1, z], [x, y, z - 1], [x, y, z + 1]] {
                if firm(self.f, self.get(q)) && held.insert(q) {
                    todo.push_back(q);
                }
            }
        }
        let l: Vec<P3> = self
            .now
            .iter()
            .filter(|(k, v)| {
                if **v == AIR || held.contains(*k) {
                    return false;
                }
                let [x, y, z] = **k;
                let holds = |c: P3| held.contains(&c);
                if firm(self.f, **v) {
                    return true;
                }
                let beside = holds([x - 1, y, z]) || holds([x + 1, y, z]) || holds([x, y, z - 1]) || holds([x, y, z + 1]);
                let mut under = y - 1;
                // tall furniture stands on its own lower half
                while under > y - 4 && self.f.k(self.get([x, under, z])) == K_FIX {
                    under -= 1;
                }
                let stands = holds([x, under, z]) || under < self.ground(x, z);
                if self.f.hangs(**v) { !(beside || holds([x, y + 1, z]) || stands) } else { !stands }
            })
            .map(|(k, _)| *k)
            .collect();
        for k in l {
            self.now.insert(k, AIR);
        }
    }
    fn solid(&self, c: P3) -> bool {
        match self.now.get(&c) {
            Some(&v) => v != AIR && self.f.solid(v) && !matches!(v & 255, DOOR) && !self.f.hangs(v),
            None => c[1] < self.ground(c[0], c[2]) && self.land.contains_key(&(c[0], c[2])),
        }
    }
    fn stands(&self, c: P3) -> bool {
        let [x, y, z] = c;
        // nobody climbs over furniture or fences, as in route.rs
        if self.now.get(&[x, y - 1, z]).is_some_and(|v| self.f.k(*v) == K_FIX || self.f.prop(*v) || (*v >> 8 & 127) == S_FENCE as i32) {
            return false;
        }
        self.solid([x, y - 1, z]) && !self.solid(c) && !self.solid([x, y + 1, z]) && !(self.p.flood.contains(&(x, z)) && y < SEA)
    }
    fn stand(&self, q: Spot, y: i32) -> Option<P3> {
        (0..9).flat_map(|r| (-r..=r).flat_map(move |i| (-r..=r).filter(move |j: &i32| j.abs().max(i32::abs(i)) == r).map(move |j| (q.0 + i, q.1 + j)))).find_map(|c| [0, 1, -1, 2, -2, 3, -3].iter().map(|d| [c.0, y + d, c.1]).find(|c| self.stands(*c)))
    }
    /// Everywhere one can walk from a place, with the number of steps.
    fn reach(&self, from: P3) -> HashMap<P3, i32> {
        let mut o = HashMap::from([(from, 0)]);
        let mut todo = VecDeque::from([from]);
        while let Some(c) = todo.pop_front() {
            let n = o[&c];
            for d in SIDES {
                for y in [0, 1, -1] {
                    let q = [c[0] + d[0], c[1] + y, c[2] + d[1]];
                    if (y == 1 && self.solid([c[0], c[1] + 2, c[2]])) || (y == -1 && self.solid([q[0], c[1] + 1, q[2]])) || o.contains_key(&q) || !self.stands(q) || !self.land.contains_key(&(q[0], q[2])) {
                        continue;
                    }
                    o.insert(q, n + 1);
                    todo.push_back(q);
                }
            }
        }
        o
    }
    /// In front of the door of a building.
    fn door(&self, i: usize) -> Option<P3> {
        let h = &self.homes[i];
        // the place of a lot is its door
        self.stand((h.at[0], h.at[2]), h.at[1])
    }
    /// The place in a building that lies furthest from its door, for the chest, and the pages on the way.
    fn end_of(&mut self, start: P3, i: usize) -> Option<P3> {
        let far = self.reach(start);
        let (a, y, top) = (self.homes[i].area, self.homes[i].at[1], self.homes[i].top);
        let mut l: Vec<(i32, P3)> = far
            .iter()
            .filter(|(c, _)| c[0] > a[0] + 1 && c[0] < a[2] - 1 && c[2] > a[1] + 1 && c[2] < a[3] - 1 && c[1] >= y && c[1] < top)
            .filter(|(c, _)| SIDES.iter().filter(|d| self.f.full(self.get([c[0] + d[0], c[1], c[2] + d[1]]))).count() >= 1)
            // one side stays free to open it from
            .map(|(c, n)| (*n, *c))
            .collect();
        // not at the top of a tower, where stairs may be gone
        l.sort_by_key(|q| (q.1[1] > y + 6, -q.0, q.1));
        let (_, c) = *l.first()?;
        self.put(c[0], c[1], c[2], CHEST);
        Some(c)
    }
    /// A way over the ground that goes around houses and keeps to the streets.
    fn path(&self, a: Spot, b: Spot) -> Option<Vec<Spot>> {
        let mut near: HashSet<Spot> = HashSet::new();
        for p in self.streets.iter().flatten() {
            for i in -2..=2 {
                for j in -2..=2 {
                    near.insert((floor(p[0]) + i, floor(p[1]) + j));
                }
            }
        }
        let shut = |q: Spot| (q.0 - b.0).abs().max((q.1 - b.1).abs()) > 2 && self.homes.iter().any(|h| h.rooms > 0 && q.0 >= h.area[0] && q.0 <= h.area[2] && q.1 >= h.area[1] && q.1 <= h.area[3]);
        let mut cost: HashMap<Spot, (i32, Spot)> = HashMap::from([(a, (0, a))]);
        let mut todo = std::collections::BinaryHeap::from([(std::cmp::Reverse(0), a)]);
        while let Some((std::cmp::Reverse(n), q)) = todo.pop() {
            if q == b {
                let mut l = vec![b];
                while l[l.len() - 1] != a {
                    l.push(cost[&l[l.len() - 1]].1);
                }
                l.reverse();
                return Some(l);
            }
            if n > cost[&q].0 {
                continue;
            }
            for d in SIDES {
                let c = (q.0 + d[0], q.1 + d[1]);
                if !self.land.contains_key(&c) || shut(c) {
                    continue;
                }
                let m = n + if near.contains(&c) { 2 } else { 5 };
                if cost.get(&c).is_none_or(|o| m < o.0) {
                    cost.insert(c, (m, q));
                    todo.push((std::cmp::Reverse(m), c));
                }
            }
        }
        None
    }
    /// The roads that once led here, less of them the further away.
    fn ways(&mut self) {
        let (cx, cz) = (self.s.x as f64, self.s.z as f64);
        let ends: Vec<[f64; 4]> = self.streets.iter().filter_map(|s| s.last()).filter(|p| hypot(p[0] - cx, p[1] - cz) > self.s.radius * 0.72).copied().collect();
        for e in ends.iter().take(4) {
            let l = hypot(e[0] - cx, e[1] - cz);
            let (ux, uz) = ((e[0] - cx) / l, (e[1] - cz) / l);
            let mut u = l;
            while u < 126. {
                let bend = 5. * self.w.n.n2(u * 0.05 + cx, cz * 0.1);
                let (x, z) = (cx + ux * u - uz * bend * (u - l) / 40., cz + uz * u + ux * bend * (u - l) / 40.);
                for i in -1..=1 {
                    for j in -1..=1 {
                        let q = (floor(x) + i, floor(z) + j);
                        let h = self.h(q.0, q.1);
                        if h > SEA as f64 + 0.8 && self.w.n.hash(q.0, q.1, 1760) < 0.95 - 0.55 * (u - l) / (126. - l) {
                            self.p.paint(q.0, floor(h - 0.5), q.1, PATH, 0, 0);
                        }
                    }
                }
                u += 1.;
            }
        }
        // grass between the stones
        let l: Vec<Spot> = { let mut l: Vec<Spot> = self.p.paint.keys().copied().collect(); l.sort(); l };
        for q in l {
            if self.noise(q.0, 7, q.1, 0.19) > 0.28 && let Some(c) = self.p.paint.get_mut(&q) && c[1] == PATH {
                c[1] = 0;
                c[2] = if self.w.n.hash(q.0, q.1, 1761) < 0.4 { TALLGRASS } else { 0 };
            }
        }
    }
    /// The pages.
    fn finish(&mut self, event: i32, prize: P3) {
        // on the square, where people come in
        let q = (self.s.x + if event == BELLFALL { 0 } else { 4 }, self.s.z + if event == BELLFALL { 0 } else { 3 });
        let mut best: Option<P3> = None;
        for r in 0..14 {
            for i in -r..=r {
                for j in -r..=r {
                    let c = (q.0 + i, q.1 + j);
                    if best.is_some() || i32::max(i32::abs(i), i32::abs(j)) != r || self.keep.contains(&c) || self.p.flood.contains(&c) || self.p.foot.contains(&c) {
                        continue;
                    }
                    best = [0, 1, -1].iter().map(|d| [c.0, self.ground(c.0, c.1) + d, c.1]).find(|c| self.stands(*c) && *c != prize);
                }
            }
        }
        self.book = best.unwrap_or([q.0, self.ground(q.0, q.1), q.1]);
        let b = self.book;
        self.put(b[0], b[1], b[2], at(prop::LECTERN, 0, 0));
    }
    /// Everything back into the plan.
    fn pack(&mut self) {
        self.p.cells = std::mem::take(&mut self.soft);
        for (k, v) in std::mem::take(&mut self.now) {
            self.p.add(k[0], k[1], k[2], v, 0);
        }
    }
}
fn what_of(v: i32) -> i32 {
    crate::build::facts::what(v)
}
fn lib_wall(v: i32) -> bool {
    matches!(v, HEWN_LIMESTONE | GOTHIC_ASHLAR | MOSSBOUND_RUINS | CRUMBLING_MASONRY | POLISHED_GRANITE | FIELDSTONE)
}

/// Collects a tree.
struct Leaves {
    l: Vec<(P3, i32)>,
}
impl Put for Leaves {
    fn put(&mut self, x: i32, y: i32, z: i32, v: u16) {
        self.l.push(([x, y, z], v as i32));
    }
}
