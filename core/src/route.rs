//! A walkable way between two places: around walls, through doors, up steps, over the smooth ground, on the road where there is
//! one. Route.java does the same: change both.
use crate::blocks::*;
use crate::body::Land;
use std::collections::{HashMap, HashSet};

const MAX: usize = 16000;
const SPAN: i32 = 250;
const SPIKES: u16 = 170;

/// What is to be looked at next, cheapest first. Among equals it gives the same one as Java's PriorityQueue.
#[derive(Default)]
struct Queue(Vec<(i64, usize)>);
impl Queue {
    fn add(&mut self, e: (i64, usize)) {
        let q = &mut self.0;
        let mut k = q.len();
        q.push(e);
        while k > 0 {
            let up = (k - 1) / 2;
            if e.0 >= q[up].0 {
                break;
            }
            q[k] = q[up];
            k = up;
        }
        q[k] = e;
    }
    fn poll(&mut self) -> Option<(i64, usize)> {
        let q = &mut self.0;
        let first = *q.first()?;
        let e = q.pop()?;
        let n = q.len();
        if n > 0 {
            let mut k = 0;
            while k < n / 2 {
                let mut c = 2 * k + 1;
                if c + 1 < n && q[c].0 > q[c + 1].0 {
                    c += 1;
                }
                if e.0 <= q[c].0 {
                    break;
                }
                q[k] = q[c];
                k = c;
            }
            q[k] = e;
        }
        Some(first)
    }
}
struct Place {
    x: i32,
    z: i32,
    y: f64,
    cost: f64,
    from: Option<usize>,
    shut: bool,
}
pub struct Route<'a, 'b> {
    w: &'a Land<'b>,
    /// Town gates, which people pass even when they are shut.
    gates: HashSet<[i32; 3]>,
    s: [i32; 2],
    t: [i32; 2],
    ty: f64,
    seen: HashMap<i32, usize>,
    p: Vec<Place>,
    open: Queue,
    best: usize,
    near: f64,
}
fn floor(x: f64) -> i32 {
    x.floor() as i32
}
impl Route<'_, '_> {
    fn left(&self, x: i32, z: i32) -> f64 {
        let (a, b) = ((x - self.t[0]).abs() as f64, (z - self.t[1]).abs() as f64);
        (a.max(b) + 0.41 * a.min(b)) * 1.06
    }
    fn add(&mut self, x: i32, z: i32, y: f64, cost: f64, from: Option<usize>) {
        let key = (x - self.s[0] + SPAN) | (z - self.s[1] + SPAN) << 9 | (floor(y + 0.3) & 511) << 18;
        let left = self.left(x, z);
        let rank = ((cost + left) * 1000.) as i64;
        if let Some(&o) = self.seen.get(&key) {
            let p = &mut self.p[o];
            if !p.shut && p.cost > cost {
                (p.cost, p.from, p.y) = (cost, from, y);
                self.open.add((rank, o));
            }
            return;
        }
        let n = self.p.len();
        self.p.push(Place { x, z, y, cost, from, shut: false });
        self.seen.insert(key, n);
        self.open.add((rank, n));
        let d = left + (y - self.ty).abs() * 0.5;
        if d < self.near {
            (self.near, self.best) = (d, n);
        }
    }
    fn solid(&self, x: f64, y: f64, z: f64) -> bool {
        self.w.solid(x, y, z) && (self.gates.is_empty() || !self.gates.contains(&[floor(x), floor(y), floor(z)]))
    }
    /// Floor height one can step onto from height fy.
    fn stand(&self, x: f64, z: f64, fy: f64) -> Option<f64> {
        if self.solid(x, fy + 1.05, z) {
            return None;
        }
        let mut q = fy + 0.8;
        let h = loop {
            if q <= fy - 1.4 {
                return None;
            }
            if self.solid(x, q, z) {
                let (mut a, mut b) = (q, q + 0.25);
                for _ in 0..3 {
                    let m = (a + b) / 2.;
                    if self.solid(x, m, z) { a = m } else { b = m }
                }
                break b;
            }
            q -= 0.25;
        };
        if self.solid(x, h + 0.45, z) || self.solid(x, h + 1.0, z) || self.solid(x, h + 1.5, z) {
            return None;
        }
        let (cx, cz) = (floor(x), floor(z));
        if self.w.id(cx, floor(h + 0.1), cz) == SPIKES {
            return None;
        }
        // nobody climbs over furniture or fences
        let under = (h - 0.06).floor();
        let v = self.w.get(cx, under as i32, cz);
        let id = (v & 255) as usize;
        let kind = &self.w.rules.kind;
        if self.w.rules.prop[id] && h - under > 0.2 || (v >> 8 & 127) == S_FENCE && kind[id] == K_CUBE {
            return None;
        }
        (kind[self.w.id(cx, floor(h + 0.2), cz) as usize] != K_FLUID).then_some(h)
    }
    fn price(&self, x: i32, z: i32, h: f64, from: f64) -> f64 {
        let v = self.w.id(x, floor(h - 0.3), z);
        (if v == PATH || (P_OAK..=PLASTER).contains(&v) { 0.7 } else if v == TILTH { 2. } else { 1.1 }) + (h - from).abs() * 1.4
    }
    fn way(&self, last: usize) -> Vec<[f64; 3]> {
        let mut o: Vec<_> = std::iter::successors(Some(last), |&k| self.p[k].from).map(|k| [self.p[k].x as f64 + 0.5, self.p[k].y, self.p[k].z as f64 + 0.5]).collect();
        o.reverse();
        o
    }
    fn search(&mut self) -> Option<Vec<[f64; 3]>> {
        loop {
            self.w.rest();
            let next = self.open.poll();
            let Some((_, i)) = next.filter(|_| self.p.len() <= MAX) else {
                return (self.near < 2.5).then(|| self.way(self.best));
            };
            if self.p[i].shut {
                continue;
            }
            self.p[i].shut = true;
            let Place { x: cx, z: cz, y, cost, .. } = self.p[i];
            if cx == self.t[0] && cz == self.t[1] && (y - self.ty).abs() < 1.6 {
                return Some(self.way(i));
            }
            let mut free = [false; 4];
            for (k, (ax, az)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
                let (x, z) = (cx + ax, cz + az);
                let (mx, mz) = (x as f64 + 0.5, z as f64 + 0.5);
                if (x - self.s[0]).abs() >= SPAN || (z - self.s[1]).abs() >= SPAN || !self.w.ready(mx, mz) {
                    continue;
                }
                let Some(h) = self.stand(mx, mz, y) else { continue };
                free[k] = true;
                // a jump, where steps lead up as well
                let edge = |c: i32, n: i32| (c + n) as f64 * 0.5 + 0.5 + (n - c) as f64 * 0.1;
                let jump = h - y > 0.8 && self.solid(edge(cx, x), y + 0.75, edge(cz, z));
                let c = cost + self.price(x, z, h, y) + if jump { 3. } else { 0. };
                self.add(x, z, h, c, Some(i));
            }
            for k in 0..4 {
                let (a, b) = (k & 1, 2 + (k >> 1));
                if !free[a] || !free[b] {
                    continue;
                }
                let (x, z) = (cx + if a == 0 { 1 } else { -1 }, cz + if b == 2 { 1 } else { -1 });
                if let Some(q) = self.stand(x as f64 + 0.5, z as f64 + 0.5, y) {
                    self.add(x, z, q, cost + 1.41 * self.price(x, z, q, y), Some(i));
                }
            }
        }
    }
}
/// The cells to walk through, each x, floor height, z. None when there is no way.
pub fn find(w: &Land, from: [f64; 3], to: [f64; 3], gates: &[[i32; 3]]) -> Option<Vec<[f64; 3]>> {
    let (s, t) = ([floor(from[0]), floor(from[2])], [floor(to[0]), floor(to[2])]);
    if (t[0] - s[0]).abs() >= SPAN || (t[1] - s[1]).abs() >= SPAN {
        return None;
    }
    let gates = gates.iter().copied().collect();
    let mut r = Route { w, gates, s, t, ty: to[1], seen: HashMap::new(), p: Vec::new(), open: Queue::default(), best: 0, near: 1e9 };
    r.add(s[0], s[1], from[1], 0., None);
    r.search()
}
