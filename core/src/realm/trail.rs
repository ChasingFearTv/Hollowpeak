//! Trails of realm/: from settlement to settlement over the easiest ground, with bridges and signposts, and what is left of the roads to
//! the ruins. A line depends only on where settlements, ruins and deep places lie, never on a finished plan, so towns can ask where to
//! put their gates and nobody waits for anybody.
use super::region::{RUINS, VILLAGE};
use crate::build::facts::{at, sh};
use crate::build::ids::*;
use crate::build::plan::{About, Gen, Plan};
use crate::build::sites::{LARGE, Site};
use crate::exact::hypot;
use crate::world::{Cell, Col, Walker, World};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Reverse;
use std::sync::Arc;

/// Kinds of plans: the trails that begin at the settlement of a cell, and the road to the ruin of a cell.
pub const TRAIL: i32 = 14;
pub const BROKEN: i32 = 15;
/// How far a trail may lie from the cell it belongs to.
pub const FAR: i32 = 1300;
/// Half the width of a trail.
const WIDE: f64 = 1.55;
/// Steps of the search.
const G: f64 = 9.;

fn floor(v: f64) -> i32 {
    v.floor() as i32
}

/// Where the streets of a settlement end and the trails begin.
pub fn rim(s: &Site, size: i32) -> f64 {
    s.radius + [2., 4., 10., 14.][size as usize]
}

/// The course of a trail, without what is built along it.
pub struct Line {
    pub from: Cell,
    pub to: Cell,
    /// Every two blocks: x, z and direction. Only what lies outside both places.
    pub points: Vec<[f64; 4]>,
    /// From middle to middle, in blocks.
    pub len: f64,
    /// Blocks of sixteen it runs through.
    tiles: HashSet<Cell>,
}
impl Line {
    fn new(from: Cell, to: Cell, points: Vec<[f64; 4]>, len: f64) -> Line {
        let mut tiles = HashSet::new();
        for p in &points {
            for (dx, dz) in [(-3., -3.), (3., -3.), (-3., 3.), (3., 3.)] {
                tiles.insert((floor(p[0] + dx) >> 4, floor(p[1] + dz) >> 4));
            }
        }
        Line { from, to, points, len, tiles }
    }
    pub fn near(&self, x: f64, z: f64, r: f64) -> bool {
        let span = |v: f64| floor(v - r) >> 4..=floor(v + r) >> 4;
        span(x).any(|i| span(z).any(|j| self.tiles.contains(&(i, j)))) && self.points.iter().any(|p| (p[0] - x).abs().max((p[1] - z).abs()) < r + 3.)
    }
}

/// What a signpost points at.
#[derive(Clone, Debug)]
pub struct Arrow {
    /// The way to go here, as eighths of a turn from east over south.
    pub way: i32,
    /// 0 to 3 a settlement by its size, 4 a ruin.
    pub kind: i32,
    pub seed: i32,
    pub x: i32,
    pub z: i32,
    pub far: i32,
}
pub struct Post {
    pub at: [i32; 3],
    pub arrows: Vec<Arrow>,
}
pub struct Trail {
    pub posts: Vec<Post>,
}
impl Trail {
    /// In the order in which Trail.java reads them.
    pub fn numbers(&self, o: &mut Vec<f64>) {
        o.push(self.posts.len() as f64);
        for p in &self.posts {
            o.extend(p.at.map(f64::from));
            o.push(p.arrows.len() as f64);
            for a in &p.arrows {
                o.extend([a.way, a.kind, a.seed, a.x, a.z, a.far].map(f64::from));
            }
        }
    }
}

/// The road from a ruin to the trail it once belonged to: the line, the cell and direction of that trail, and the point where they meet.
pub struct Lost {
    pub line: Line,
    pub host: (Cell, i32),
    pub joint: usize,
}

impl World {
    /// The trail from the settlement of a cell to the next one in the east (0) or in the south (1).
    pub fn trail(&self, m: &mut Walker, k: Cell, d: i32) -> Option<Arc<Line>> {
        let key = (k.0 * 4 + d, k.1);
        self.lines.get(key).unwrap_or_else(|| {
            let l = self.drawn(m, k, d).map(Arc::new);
            self.lines.put(key, l, usize::MAX)
        })
    }
    fn drawn(&self, m: &mut Walker, k: Cell, d: i32) -> Option<Line> {
        let a = self.site(m, k)?;
        // past a cell without a settlement
        let (to, b) = (1..=2).find_map(|n| {
            let q = if d == 0 { (k.0 + n, k.1) } else { (k.0, k.1 + n) };
            Some((q, self.site(m, q)?))
        })?;
        let (from, end) = ([a.x as f64 + 0.5, a.z as f64 + 0.5], [b.x as f64 + 0.5, b.z as f64 + 0.5]);
        let l = self.easy(m, from, end, &[k, to], None)?;
        let len = l.len() as f64 * 2.;
        let out = |p: &[f64; 4], s: &Site| hypot(p[0] - s.x as f64 - 0.5, p[1] - s.z as f64 - 0.5) > rim(s, s.size);
        let mut i = l.iter().rposition(|p| !out(p, &a)).map_or(0, |i| i + 1);
        let mut n = l[i..].iter().position(|p| !out(p, &b)).map_or(l.len(), |n| n + i);
        // it has to end on dry ground: water at the rim is crossed before the town begins
        let mut o = Col::DRY;
        let mut wet = |p: &[f64; 4]| {
            self.column(m, p[0], p[1], &mut o);
            o.h < SEA as f64 + 1.2 || o.edge < 2.
        };
        while i > 0 && l[i..(i + 5).min(l.len())].iter().any(&mut wet) {
            i -= 1;
        }
        while n < l.len() && l[n.max(5) - 5..n].iter().any(&mut wet) {
            n += 1;
        }
        let deep = |p: Option<&[f64; 4]>, s: &Site| p.is_some_and(|p| hypot(p[0] - s.x as f64, p[1] - s.z as f64) < s.radius * 0.45);
        if deep(l.get(i), &a) || deep(l.get(n.max(1) - 1), &b) {
            return None;
        }
        Some(Line::new(k, to, l[i..n].to_vec(), len))
    }
    /// The easiest way over the land: around hills, buildings and water, but over a bridge where that is much shorter.
    fn easy(&self, m: &mut Walker, a: [f64; 2], b: [f64; 2], own: &[Cell], ruin: Option<Cell>) -> Option<Vec<[f64; 4]>> {
        let (mid, half) = ([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], hypot(a[0] - b[0], a[1] - b[1]) / 2. + 130.);
        let mut avoid: Vec<[f64; 3]> = self.dens_near(m, mid[0], mid[1], half, 2).iter().map(|d| [d.x as f64, d.z as f64, 32.]).collect();
        avoid.extend(self.chasms_near(m, mid[0], mid[1], half).iter().map(|q| [q[0], q[1], q[2] + 9.]));
        let near = |c: i32| {
            let c = c as f64;
            (floor((mid[0] - half) / c)..=floor((mid[0] + half) / c)).flat_map(move |i| (floor((mid[1] - half) / c)..=floor((mid[1] + half) / c)).map(move |j| (i, j)))
        };
        for q in near(RUINS).filter(|q| Some(*q) != ruin) {
            avoid.extend(self.ruin(m, q).map(|s| [s.x as f64, s.z as f64, s.radius + 16.]));
        }
        for q in near(self.spacing()).filter(|q| !own.contains(q)) {
            avoid.extend(self.site(m, q).map(|s| [s.x as f64, s.z as f64, rim(&s, s.size) + 8.]));
        }
        let belt: Vec<[f64; 3]> = own.iter().filter_map(|q| self.site(m, *q)).map(|s| [s.x as f64, s.z as f64, s.radius - 12.]).collect();
        let cell = |p: [f64; 2]| ((p[0] / G).floor() as i32, (p[1] / G).floor() as i32);
        let (from, to) = (cell(a), cell(b));
        let mid = |c: Cell| ((c.0 as f64 + 0.5) * G, (c.1 as f64 + 0.5) * G);
        let mut land: HashMap<Cell, (f64, bool)> = HashMap::new();
        let mut o = Col::DRY;
        let mut look = |m: &mut Walker, c: Cell| {
            *land.entry(c).or_insert_with(|| {
                let (x, z) = mid(c);
                self.column(m, x, z, &mut o);
                (o.h, o.h < SEA as f64 + 1. || o.edge < 1.5)
            })
        };
        let mut seen: HashMap<Cell, (f64, Cell)> = HashMap::from([(from, (0., from))]);
        let mut done: HashSet<Cell> = HashSet::new();
        let mut open = BinaryHeap::from([(Reverse(0i64), from)]);
        while let Some((_, c)) = open.pop() {
            if c == to {
                break;
            }
            if !done.insert(c) {
                continue;
            }
            if done.len() > 9000 {
                return None;
            }
            let cost = seen[&c].0;
            let h = look(m, c);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (c.0 + dx, c.1 + dz);
                let (u, v) = mid(n);
                if done.contains(&n) || hypot(u - (a[0] + b[0]) / 2., v - (a[1] + b[1]) / 2.) > half {
                    continue;
                }
                let o = look(m, n);
                let len = G * if dx != 0 && dz != 0 { 1.4142 } else { 1. };
                let rise = (o.0 - h.0).abs() / len;
                let mut k = if o.1 || h.1 { len * 6. } else { len * (1. + rise * rise * 45.) };
                // straight away from the wall, not along it
                if belt.iter().any(|q| (q[2]..q[2] + 44.).contains(&hypot(q[0] - u, q[1] - v))) {
                    k += len * 2.;
                }
                if avoid.iter().any(|q| hypot(q[0] - u, q[1] - v) < q[2]) {
                    k += 260.;
                }
                let k = cost + k + self.n.hash(n.0, n.1, 1795) * 3.;
                if seen.get(&n).is_none_or(|s| k < s.0) {
                    seen.insert(n, (k, c));
                    let left = hypot((n.0 - to.0) as f64, (n.1 - to.1) as f64) * G;
                    open.push((Reverse(((k + left) * 64.) as i64), n));
                }
            }
        }
        let mut l = vec![b];
        let mut c = to;
        seen.get(&c)?;
        let mut wet = 0;
        while let Some(&(_, p)) = seen.get(&c) {
            if p == c {
                break;
            }
            c = p;
            // nobody builds a bridge over a whole bay
            wet = if look(m, c).1 { wet + 1 } else { 0 };
            if wet > 8 {
                return None;
            }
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
        Some(super::town::even(&l))
    }
    /// Where one can go from a settlement: the next one, and the trail.
    pub fn ways(&self, m: &mut Walker, k: Cell) -> Vec<(Cell, Arc<Line>)> {
        let mut o = vec![];
        for d in 0..2 {
            if let Some(l) = self.trail(m, k, d) {
                o.push((l.to, l));
            }
            for n in 1..=2 {
                let q = if d == 0 { (k.0 - n, k.1) } else { (k.0, k.1 - n) };
                if let Some(l) = self.trail(m, q, d).filter(|l| l.to == k) {
                    o.push((q, l));
                }
            }
        }
        o
    }
    /// The first part of every trail that leaves a settlement, from its streets to beyond any wall.
    pub fn arrivals(&self, m: &mut Walker, k: Cell) -> Vec<Vec<[f64; 2]>> {
        let part = |p: &[f64; 4]| [p[0], p[1]];
        self.ways(m, k).iter().filter(|q| !q.1.points.is_empty()).map(|(_, l)| if l.from == k { l.points.iter().take(26).map(part).collect() } else { l.points.iter().rev().take(26).map(part).collect() }).collect()
    }
    /// The nearest large town along the trails: its cell, the next settlement on the way there and how far it is.
    pub fn hub(&self, m: &mut Walker, k: Cell) -> Option<(Cell, Cell, f64)> {
        self.hubs.get(k).unwrap_or_else(|| {
            let h = self.seek(m, k);
            self.hubs.put(k, h, usize::MAX)
        })
    }
    fn seek(&self, m: &mut Walker, k: Cell) -> Option<(Cell, Cell, f64)> {
        let mut open = BinaryHeap::from([(Reverse(0i64), k, k)]);
        let mut seen = HashSet::new();
        while let Some((Reverse(far), c, first)) = open.pop() {
            if !seen.insert(c) {
                continue;
            }
            if self.site(m, c).is_some_and(|s| s.size == LARGE) {
                return Some((c, first, far as f64));
            }
            if seen.len() > 26 {
                break;
            }
            for (n, l) in self.ways(m, c) {
                if !seen.contains(&n) {
                    open.push((Reverse(far + l.len as i64), n, if c == k { n } else { first }));
                }
            }
        }
        None
    }
    /// What is left of the road to the ruin of a cell.
    pub fn lost(&self, m: &mut Walker, k: Cell) -> Option<Arc<Lost>> {
        self.losts.get(k).unwrap_or_else(|| {
            let l = self.forgotten(m, k).map(Arc::new);
            self.losts.put(k, l, usize::MAX)
        })
    }
    fn forgotten(&self, m: &mut Walker, k: Cell) -> Option<Lost> {
        let s = self.ruin(m, k)?;
        let (x, z, c) = (s.x as f64 + 0.5, s.z as f64 + 0.5, self.spacing());
        let mut best = (900., None);
        let (i, j) = (s.x.div_euclid(c), s.z.div_euclid(c));
        for a in i - 2..=i + 1 {
            for b in j - 2..=j + 1 {
                for d in 0..2 {
                    let Some(l) = self.trail(m, (a, b), d) else { continue };
                    // not where the trail is still among the last houses
                    for n in 12..l.points.len().max(24) - 12 {
                        let Some(p) = l.points.get(n) else { break };
                        let far = hypot(p[0] - x, p[1] - z);
                        if far < best.0 {
                            best = (far, Some(((a, b), d, n, [p[0], p[1]])));
                        }
                    }
                }
            }
        }
        let (cell, d, n, p) = best.1?;
        let l = self.easy(m, p, [x, z], &[], Some(k))?;
        let end = l.iter().position(|p| hypot(p[0] - x, p[1] - z) < rim(&s, VILLAGE))?;
        let len = l.len() as f64 * 2.;
        Some(Lost { line: Line::new(cell, k, l[..end].to_vec(), len), host: (cell, d), joint: n })
    }
    /// Does a trail pass this close? Buildings that stand alone keep away from them.
    pub fn trail_near(&self, m: &mut Walker, x: f64, z: f64, r: f64) -> bool {
        if !self.style.realms {
            return false;
        }
        let c = self.spacing();
        let (i, j) = (floor(x).div_euclid(c), floor(z).div_euclid(c));
        for a in i - 2..=i + 1 {
            for b in j - 2..=j + 1 {
                for d in 0..2 {
                    if self.trail(m, (a, b), d).is_some_and(|l| l.near(x, z, r)) {
                        return true;
                    }
                }
            }
        }
        let (i, j) = (floor(x).div_euclid(RUINS), floor(z).div_euclid(RUINS));
        (i - 1..=i + 1).any(|a| (j - 1..=j + 1).any(|b| self.lost(m, (a, b)).is_some_and(|l| l.line.near(x, z, r))))
    }
    /// A place beside a signpost not far from here, for whoever starts a journey: x, z and the way to look.
    pub fn wayside(&self, m: &mut Walker, x: f64, z: f64) -> Option<[f64; 4]> {
        let c = self.spacing();
        let (i, j) = (floor(x).div_euclid(c), floor(z).div_euclid(c));
        let mut l = vec![];
        for a in i - 2..=i + 1 {
            for b in j - 2..=j + 1 {
                for d in 0..2 {
                    let Some(t) = self.trail(m, (a, b), d) else { continue };
                    let ends = [t.from, t.to].map(|q| self.site(m, q).map_or(0, |s| s.size));
                    for n in stops(t.points.len()) {
                        let p = t.points[n];
                        let far = hypot(p[0] - x, p[1] - z);
                        // towards the end where a village lies, the closer one first
                        let ahead = |e: usize| if e == 1 { (t.points.len() - n) as f64 } else { n as f64 } + if ends[e] == VILLAGE { 0. } else { 400. };
                        let e = usize::from(ahead(1) < ahead(0));
                        if far < 520. && ends[e] == VILLAGE {
                            l.push((far, p, if e == 1 { 1. } else { -1. }));
                        }
                    }
                }
            }
        }
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut o = Col::DRY;
        let mut best: Option<(f64, [f64; 4])> = None;
        for (far, p, way) in l {
            // a few steps before the post, on the trail
            let (x, z) = (p[0] - p[2] * way * 7., p[1] - p[3] * way * 7.);
            self.column(m, x, z, &mut o);
            if o.h < SEA as f64 + 2. || o.edge < 4. || o.mm > 0.1 || !self.chasms_near(m, x, z, 30.).is_empty() || self.door(m, x, z, 40.) {
                continue;
            }
            let bad = far / 260. + self.missing(m, x, z) * 2.;
            if best.is_none_or(|b| bad < b.0) {
                best = Some((bad, [x, z, o.h, crate::exact::atan2(p[3] * way, p[2] * way)]));
            }
        }
        best.map(|b| b.1)
    }
}

/// Where the signposts of a trail of so many points stand: before each gate and every now and then between them.
fn stops(n: usize) -> Vec<usize> {
    if n < 16 {
        return if n < 5 { vec![] } else { vec![n / 2] };
    }
    let (a, b) = (5, n - 6);
    let k = ((b - a) / 65).max(1);
    (0..=k).map(|i| a + (b - a) * i / k).collect()
}
fn eighth(dx: f64, dz: f64) -> i32 {
    (crate::exact::atan2(dz, dx) / std::f64::consts::PI * 4.).round() as i32 & 7
}

/// A trail while it is built.
struct Work<'a, 'g> {
    g: &'a mut Gen<'g>,
    p: Plan,
    posts: Vec<Post>,
    /// Heights of the columns that were brought to one.
    land: HashMap<Cell, f64>,
}

impl Gen<'_> {
    /// Kind 14: the trails to the east and to the south.
    pub fn trails(&mut self, k: Cell) -> Option<Plan> {
        let s = self.w.site(self.m, k)?;
        let w = self.w;
        let mut o = Work { p: Plan::new([s.x, s.y, s.z], "realm"), posts: vec![], land: HashMap::new(), g: self };
        for d in 0..2 {
            let Some(l) = w.trail(o.g.m, k, d).filter(|l| l.points.len() > 1) else { continue };
            o.lay(&l.points, 0., 0.);
            for n in stops(l.points.len()) {
                let arrows = o.g.along(&l, n);
                o.post(l.points[n], arrows);
            }
        }
        o.done()
    }
    /// Kind 15: a road nobody looks after any more. It is easy to see where it leaves the trail, and hard to follow close to the ruin.
    pub fn broken_road(&mut self, k: Cell) -> Option<Plan> {
        let (w, s) = (self.w, self.w.ruin(self.m, k)?);
        let l = w.lost(self.m, k).filter(|l| l.line.points.len() > 8)?;
        let host = w.trail(self.m, l.host.0, l.host.1)?;
        let mut arrows = self.along(&host, l.joint);
        let p = l.line.points[5];
        let far = |n: usize| ((l.line.points.len() - n) as f64 * 2. + s.radius) as i32;
        let ruin = |p: [f64; 4], n: usize| Arrow { way: eighth(p[2], p[3]), kind: 4, seed: s.seed, x: s.x, z: s.z, far: far(n) };
        arrows.insert(0, ruin(p, 5));
        let mut o = Work { p: Plan::new([s.x, s.y, s.z], "realm"), posts: vec![], land: HashMap::new(), g: self };
        o.lay(&l.line.points, 0.25, 0.75);
        o.post(p, arrows);
        o.done()
    }
    /// What a post at a point of a trail tells about both directions.
    fn along(&mut self, l: &Line, n: usize) -> Vec<Arrow> {
        let (w, p) = (self.w, l.points[n]);
        let mut o = vec![];
        let rest = l.points.len();
        for (to, back, way, walk) in [(l.to, l.from, 1., rest - n), (l.from, l.to, -1., n)] {
            let Some(s) = w.site(self.m, to) else { continue };
            let way = eighth(p[2] * way, p[3] * way);
            let gate = walk as f64 * 2.;
            o.push(Arrow { way, kind: s.size, seed: s.seed, x: s.x, z: s.z, far: gate as i32 });
            // the great town of the land, when this is the way there
            if let Some((c, _, far)) = w.hub(self.m, to).filter(|h| h.0 != to && h.1 != back)
                && let Some(t) = w.site(self.m, c)
            {
                o.push(Arrow { way, kind: t.size, seed: t.seed, x: t.x, z: t.z, far: (gate + s.radius + far) as i32 });
            }
        }
        o
    }
}

impl Work<'_, '_> {
    fn column(&mut self, x: i32, z: i32) -> (f64, f64) {
        let c = self.g.column(x as f64 + 0.5, z as f64 + 0.5);
        (c.h, c.edge)
    }
    /// The level on which one stands there.
    fn floor(&mut self, x: i32, z: i32) -> i32 {
        let h = self.land.get(&(x, z)).copied().unwrap_or_else(|| self.column(x, z).0);
        floor(h - 0.5) + 1
    }
    /// The ground, the colour and the bridges of a trail. a, b: how much of it is gone at its beginning and at its end.
    fn lay(&mut self, l: &[[f64; 4]], a: f64, b: f64) {
        let n = l.len();
        let sea = SEA as f64;
        let mut own = vec![];
        let mut wet = vec![];
        let mut edge = vec![];
        for p in l {
            let c = *self.g.column(p[0], p[1]);
            edge.push(c.edge);
            own.push(c.h);
            wet.push(c.h < sea + 0.9 || c.edge < 1.);
        }
        // a gorge is crossed like water
        for i in 0..n {
            let rim = |r: std::ops::RangeInclusive<usize>| own[r].iter().fold(0f64, |a, b| a.max(*b));
            wet[i] |= own[i] < rim(i.max(14) - 14..=i).min(rim(i..=(i + 14).min(n - 1))) - 9.;
        }
        let mut pin = vec![false; n];
        (pin[0], pin[n - 1]) = (true, true);
        let mut runs = vec![];
        let mut i = 0;
        while i < n {
            if !wet[i] {
                i += 1;
                continue;
            }
            let mut from = i.max(1) - 1;
            while i < n && wet[i] {
                i += 1;
            }
            let mut to = i.min(n - 1);
            // a cliff on one side: the bridge lies between both heights and begins where the bank may be cut
            let high = (own[from] - own[to]).abs() > 3.;
            if high {
                while from > 0 && edge[from] < 2.8 && !wet[from - 1] && own[from] > own[to] {
                    from -= 1;
                }
                while to + 1 < n && edge[to] < 2.8 && !wet[to + 1] && own[to] > own[from] {
                    to += 1;
                }
                i = i.max(to);
            }
            let mut water = sea;
            for p in &l[from..=to] {
                water = water.max(self.g.column(p[0], p[1]).wl);
            }
            let bank = if high { own[from].min(own[to]) + 1.5 } else { own[from].max(own[to]) };
            let top = (floor(bank - 0.5) + 1).max(water.ceil() as i32 + 1);
            for k in from..=to {
                (own[k], pin[k]) = (top as f64 - 0.4, true);
            }
            runs.push((from, to, top));
        }
        let mut h = super::town::smooth(&own, &pin);
        super::town::ease(&mut h, &pin, 60);
        // the ground beside it, as gently as it goes
        let mut near: HashMap<Cell, (f64, f64, f64)> = HashMap::new();
        for (p, y) in l.iter().zip(&h) {
            for z in floor(p[1]) - 7..=floor(p[1]) + 7 {
                for x in floor(p[0]) - 7..=floor(p[0]) + 7 {
                    let d = (hypot(x as f64 + 0.5 - p[0], z as f64 + 0.5 - p[1]) - WIDE - 0.3).max(0.);
                    if d < 5.5 {
                        let w = 1. / (0.4 + d * d);
                        let e = near.entry((x, z)).or_insert((9., 0., 0.));
                        *e = (e.0.min(d), e.1 + y * w * w, e.2 + w * w);
                    }
                }
            }
        }
        for (&(x, z), &(u, sum, all)) in &near {
            let (h, edge) = self.column(x, z);
            if h < sea + 0.9 || edge < 0.6 {
                continue;
            }
            let r = sum / all;
            let to = h.clamp(r - 0.4 * u - 0.09 * u * u, r + 0.42 * u + 0.12 * u * u);
            if (to - h).abs() < 0.04 || edge < 2.5 && to < h {
                continue;
            }
            self.land.insert((x, z), to);
            self.p.level.insert((x, z), [h as f32, to as f32]);
            self.p.grow(x, z);
        }
        let n2 = |x: i32, z: i32, s: f64| self.g.w.n.n2(x as f64 * s, z as f64 * s);
        let mut way = HashSet::new();
        for (i, p) in l.iter().enumerate() {
            let gone = a + (b - a) * i as f64 / n as f64;
            for t in [0., 1.] {
                let (px, pz) = (p[0] + p[2] * t, p[1] + p[3] * t);
                for z in floor(pz) - 2..=floor(pz) + 2 {
                    for x in floor(px) - 2..=floor(px) + 2 {
                        if hypot(x as f64 + 0.5 - px, z as f64 + 0.5 - pz) < WIDE + 0.45 * n2(x, z, 0.31) && (gone == 0. || n2(x, z, 0.13) * 0.5 + self.g.w.n.hash(x, z, 1796) * 0.5 > gone - 0.35) {
                            way.insert((x, z));
                        }
                    }
                }
            }
            let (x, z) = (floor(p[0]), floor(p[1]));
            self.p.busy(x - 3, z - 3, x + 3, z + 3);
            self.p.grow(x - 3, z - 3);
            self.p.grow(x + 3, z + 3);
        }
        for (x, z) in way {
            let (h, edge) = self.column(x, z);
            if h >= sea + 0.6 && edge >= 0.6 {
                let y = self.floor(x, z);
                self.p.paint(x, y, z, PATH, 0, 0);
                // no rock hangs into the way
                for h in 1..5 {
                    self.p.add(x, y + h, z, AIR, 0);
                }
            }
        }
        for (from, to, top) in runs {
            self.bridge(&l[from..=to], top, a > 0.);
        }
    }
    /// Planks on posts from bank to bank. A forgotten one has lost its rails and some of its planks.
    fn bridge(&mut self, l: &[[f64; 4]], top: i32, old: bool) {
        let deck = self.g.w.facts.sh(P_OAK, S_CUBE);
        let mut done: HashMap<Cell, bool> = HashMap::new();
        for p in l {
            for k in -5i32..=5 {
                for along in [0., 0.7, 1.4] {
                    let o = k as f64 * 0.5;
                    let c = (floor(p[0] - p[3] * o + p[2] * along), floor(p[1] + p[2] * o + p[3] * along));
                    *done.entry(c).or_insert(true) &= k.abs() >= 5;
                }
            }
        }
        let mut cells: Vec<(Cell, bool)> = done.into_iter().collect();
        cells.sort();
        for ((x, z), rail) in cells {
            let roll = self.g.w.n.hash(x, z, 1797);
            if !old || roll > 0.12 {
                self.p.add(x, top - 1, z, deck, 0);
            }
            let rock = self.column(x, z).0.ceil() as i32 + 1 - top;
            for h in 0..rock.clamp(3, 30) {
                self.p.add(x, top + h, z, if h == 0 && rail && (!old || roll > 0.6) { sh(LOG_OAK, S_FENCE) } else { AIR }, 0);
            }
            if rail && (x * 7 + z * 3) % 11 == 0 {
                if !old {
                    self.p.add(x, top + 1, z, LANTERN, 0);
                }
                let deep = top - self.column(x, z).0 as i32;
                for h in 2..deep.clamp(9, 40) {
                    self.p.add(x, top - h, z, LOG_OAK, 0);
                }
            }
        }
    }
    /// A post with boards beside the trail, and a light so that it can be seen at night.
    fn post(&mut self, p: [f64; 4], arrows: Vec<Arrow>) {
        let Some((x, z)) = [1., -1.].into_iter().map(|e| (floor(p[0] - p[3] * e * 3.2), floor(p[1] + p[2] * e * 3.2))).find(|&(x, z)| {
            let (h, edge) = self.column(x, z);
            h >= SEA as f64 + 1. && edge > 2.
        }) else {
            return;
        };
        let y = self.floor(x, z);
        for (h, v) in [(-1, COBBLE), (0, sh(LOG_OAK, S_FENCE)), (1, sh(LOG_OAK, S_FENCE)), (2, LOG_OAK), (3, LANTERN)] {
            self.p.add(x, y + h, z, v, 0);
        }
        // one board to each side of the road
        let l = if p[2].abs() > p[3].abs() { [(1, 0, 1), (-1, 0, 0)] } else { [(0, 1, 3), (0, -1, 2)] };
        for (dx, dz, side) in l {
            self.p.add(x + dx, y + 2, z + dz, at(prop::SIGN, side, 5), 0);
        }
        self.posts.push(Post { at: [x, y, z], arrows });
    }
    fn done(mut self) -> Option<Plan> {
        if self.p.paint.is_empty() {
            return None;
        }
        self.p.about = About::Trail(Trail { posts: self.posts });
        Some(self.p)
    }
}
