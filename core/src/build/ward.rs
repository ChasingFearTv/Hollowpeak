//! The defences of a town: a fence, a palisade or a real wall with a walkway, towers and gatehouses. The line runs around every house
//! and street, follows the ground, and opens at the gates, where the roads leave. Ward.java does the same: change both.
use super::facts::{at, sh};
use super::houses::{self, House, Style};
use super::ids::*;
use super::sites::Site;
use super::town::{Draft, Lot, Point};
use crate::exact::{asin, atan2, cos, hypot, sin};
use crate::noise::Noise;
use crate::world::Cell;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

/// An opening for a road.
pub struct Gate {
    pub at: [i32; 3],
    /// The way out: 0 -x, 1 +x, 2 -z, 3 +z.
    pub side: usize,
    /// The cells that close it at night.
    pub bars: Vec<[i32; 4]>,
}

/// A corner of the line. After one with a gate comes the opening.
#[derive(Clone, Copy)]
struct Corner {
    x: f64,
    z: f64,
    gate: bool,
}

pub struct Ward {
    /// 0 a fence, 1 a palisade or low wall, 2 a wall that can be walked on.
    pub level: i32,
    pub gates: Vec<Gate>,
    /// Where guards stand: x, y, z, side they look to.
    pub posts: Vec<[i32; 4]>,
    /// The way of the patrol along the inside.
    pub ring: Vec<[f64; 3]>,
    size: i32,
    radius: f64,
    style: Style,
    need: [f64; DIRS],
    cx: f64,
    cz: f64,
    line: Vec<Corner>,
    cells: HashSet<Cell>,
    ends: Vec<Point>,
    /// A settlement of realm/: every road that leaves gets its gate, right where it meets the line, or at least a gap.
    realm: bool,
    roads: Vec<Point>,
    /// How the roads of the first gates go on outside.
    pub outer: Vec<Vec<Point>>,
}

const DIRS: usize = 72;
const D: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];

fn turn(a: f64) -> f64 {
    a - 2. * PI * (a / (2. * PI) + 0.5).floor()
}
fn floor(v: f64) -> i32 {
    v.floor() as i32
}
fn stone(n: &Noise, id: [i32; 2], x: i32, y: i32, z: i32) -> i32 {
    id[usize::from(n.hash(x.wrapping_mul(31).wrapping_add(y * 7), z.wrapping_mul(17).wrapping_add(y), 811) >= 0.80)]
}

impl Ward {
    pub fn new(s: &Site, level: i32) -> Ward {
        Ward {
            level,
            gates: vec![],
            posts: vec![],
            ring: vec![],
            size: s.size,
            radius: s.radius,
            style: s.style,
            need: [0.; DIRS],
            cx: s.x as f64 + 0.5,
            cz: s.z as f64 + 0.5,
            line: vec![],
            cells: HashSet::new(),
            ends: vec![],
            realm: s.folk >= 0,
            roads: vec![],
            outer: vec![],
        }
    }
    fn angle(&self, x: f64, z: f64) -> f64 {
        atan2(z - self.cz, x - self.cx)
    }

    // ------------------------------------------------------------ the line
    fn include(&mut self, x: f64, z: f64, margin: f64) {
        let d = hypot(x - self.cx, z - self.cz);
        let a = self.angle(x, z);
        let w = atan2(margin * 1.2, d.max(4.)) + 0.05;
        for (i, n) in self.need.iter_mut().enumerate() {
            if turn((i * 2) as f64 * PI / DIRS as f64 - a).abs() < w {
                *n = n.max(d + margin);
            }
        }
    }
    fn include_area(&mut self, a: [i32; 4], m: f64) {
        for i in 0..=2 {
            for k in 0..=2 {
                self.include(a[0] as f64 + ((a[2] + 1 - a[0]) * i) as f64 / 2., a[1] as f64 + ((a[3] + 1 - a[1]) * k) as f64 / 2., m);
            }
        }
    }
    /// Finds the line around all ways. The end of each of the first so many streets is a wish for a gate.
    pub fn plan(&mut self, t: &mut Draft, streets: usize, ways: &[Point]) -> bool {
        let m = if self.level == 2 { 7.5 } else { 5. };
        let lots: Vec<[i32; 4]> = t.t.lots.iter().map(|l| l.area).collect();
        let fields = t.fields.clone();
        lots.iter().for_each(|&a| self.include_area(a, m));
        ways.iter().for_each(|p| self.include(p[0], p[1], 5.));
        let mut inside = vec![false; fields.len()];
        let n = (8 + 2 * self.size) as usize;
        let a0 = t.draw.r.next() * PI * 2. / n as f64;
        let step = 2. * PI / n as f64;
        let near = if self.level == 2 { 3. } else { 1.6 };
        for go in 0..9 {
            let mut r = vec![0f64; n];
            for (i, r) in r.iter_mut().enumerate() {
                let a = a0 + i as f64 * step;
                for (k, need) in self.need.iter().enumerate() {
                    let w = turn((k * 2) as f64 * PI / DIRS as f64 - a).abs();
                    if w < step * 0.75 {
                        *r = r.max(need / cos(w.min(step * 0.5)) * if w > step * 0.5 { 0.96 } else { 1. });
                    }
                }
            }
            for _ in 0..2 {
                for i in 0..n {
                    r[i] = r[i].max(0.80 * r[(i + 1) % n].max(r[(i + n - 1) % n]));
                }
            }
            let max = self.radius + 27.;
            self.line = (0..n)
                .map(|i| {
                    let (a, q) = (a0 + i as f64 * step, r[i].min(max));
                    Corner { x: self.cx + cos(a) * q, z: self.cz + sin(a) * q, gate: false }
                })
                .collect();
            self.gates.clear();
            let want = if self.realm { 7 } else if self.level == 0 && self.size == 0 { 2 } else { 2 + self.size as usize };
            for i in 0..streets {
                if self.gates.len() < want {
                    let l = &t.streets[i];
                    let mut e = l[l.len() - 1];
                    if self.realm {
                        // from outside to the first point within the line
                        let on = self.outer.get(i).into_iter().flatten().rev().map(|p| [p[0], p[1], 0., 0.]);
                        e = on.chain(l.iter().rev().copied()).find(|p| self.within(p[0], p[1])).unwrap_or(e);
                    }
                    self.gate(t, self.angle(e[0], e[1]));
                }
            }
            for k in 0..24 {
                if self.gates.is_empty() {
                    self.gate(t, k as f64 * 0.2618);
                }
            }
            if self.gates.is_empty() {
                return false;
            }
            if self.realm {
                self.roads = t.streets[..streets].iter().flatten().map(|p| [p[0], p[1]]).chain(self.outer.iter().flatten().copied()).collect();
            }
            // the line must not cut through a house; a field it would cut is taken in
            let mut again = false;
            let more = m + 3. + (go * 2) as f64;
            for &a in &lots {
                if self.hits(a, near) {
                    self.include_area(a, more);
                    again = true;
                }
            }
            for (&q, inside) in fields.iter().zip(&mut inside) {
                if self.hits(q, if *inside { 1.2 } else { near }) {
                    self.include_area(q, if *inside { more } else { m });
                    *inside = true;
                    again = true;
                }
            }
            if !again {
                return true;
            }
        }
        true
    }
    /// Does a place lie inside the line?
    fn within(&self, x: f64, z: f64) -> bool {
        self.sides().filter(|(p, q)| (p.z > z) != (q.z > z) && x < (q.x - p.x) * (z - p.z) / (q.z - p.z) + p.x).count() & 1 == 1
    }
    /// Every side of the line: where it begins and ends.
    fn sides(&self) -> impl Iterator<Item = (Corner, Corner)> {
        self.line.iter().copied().zip(self.line.iter().copied().cycle().skip(1))
    }
    fn hits(&self, a: [i32; 4], m: f64) -> bool {
        self.sides().any(|(p, q)| {
            let l = hypot(q.x - p.x, q.z - p.z);
            let mut d = 0.;
            while d < l {
                let x = p.x + (q.x - p.x) * d / l;
                let z = p.z + (q.z - p.z) * d / l;
                if x > a[0] as f64 - m && x < (a[2] + 1) as f64 + m && z > a[1] as f64 - m && z < (a[3] + 1) as f64 + m {
                    return true;
                }
                d += 1.;
            }
            false
        })
    }
    /// Do the finished line, a gate or a road outside need the place of a field?
    pub fn crosses(&self, f: [i32; 4]) -> bool {
        let m = [6, 8, 10][self.level as usize];
        self.hits(f, 1.2) || self.gates.iter().any(|g| (f[0] - m..=f[2] + m).contains(&g.at[0]) && (f[1] - m..=f[3] + m).contains(&g.at[2])) || self.outer.iter().flatten().any(|p| p[0] > f[0] as f64 - 2.5 && p[0] < f[2] as f64 + 3.5 && p[1] > f[1] as f64 - 2.5 && p[1] < f[3] as f64 + 3.5)
    }
    /// Would somebody who walks from one point to the other run into the line?
    pub fn cuts(&self, [a, b]: [Point; 2]) -> bool {
        self.within(a[0], a[1]) != self.within(b[0], b[1])
    }
    /// Opens the line where a direction crosses it, if the ground there is good enough.
    fn gate(&mut self, t: &mut Draft, want: f64) {
        for off in [0., 0.09, -0.09, 0.18, -0.18, 0.28, -0.28] {
            let a = want + off;
            let (ux, uz) = (cos(a), sin(a));
            let mut d = 0.;
            for (p, q) in self.sides() {
                let (ex, ez) = (q.x - p.x, q.z - p.z);
                let det = ux * ez - uz * ex;
                if det.abs() < 1e-6 {
                    continue;
                }
                let k = ((p.x - self.cx) * ez - (p.z - self.cz) * ex) / det;
                let w = ((p.x - self.cx) * uz - (p.z - self.cz) * ux) / det;
                if k > 0. && (0. ..=1.).contains(&w) {
                    if p.gate {
                        d = -1.;
                    } else if d == 0. {
                        d = k;
                    }
                }
            }
            if d <= 0. || self.gates.iter().any(|g| turn(self.angle(g.at[0] as f64 + 0.5, g.at[2] as f64 + 0.5) - a).abs() < if self.realm { 0.42 } else { 0.85 }) {
                continue;
            }
            let side = if ux.abs() > uz.abs() {
                if ux > 0. { 1 } else { 0 }
            } else if uz > 0. {
                3
            } else {
                2
            };
            let h = [3, 5, 7][self.level as usize];
            let (x, z) = (floor(self.cx + ux * d), floor(self.cz + uz * d));
            let (px, pz) = if side < 2 { (0, 1) } else { (1, 0) };
            let (mut lo, mut hi, mut wet): (f64, f64, bool) = (1e9, -1e9, false);
            for i in -1..=1 {
                for k in -1..=2 {
                    let q = t.at(x + px * i * h + D[side][0] * k * 3, z + pz * i * h + D[side][1] * k * 3);
                    (lo, hi) = (lo.min(q[0]), hi.max(q[0]));
                    wet |= q[0] < SEA as f64 + 1.2 || q[1] < 4.;
                }
            }
            if wet || hi - lo > if self.level == 2 { 3.6 } else { 2.8 } + if self.realm { 1.2 } else { 0. } {
                continue;
            }
            let y = floor((lo + hi) / 2. * 0.4 + t.h(x as f64, z as f64) * 0.6 - 0.5) + 1;
            self.gates.push(Gate { at: [x, y, z], side, bars: vec![] });
            // a straight piece across the road takes the place of the corners around it
            let w = asin(((h + 5) as f64 / d).min(0.95));
            let mut from = [x as f64 + 0.5 - (px * h) as f64, z as f64 + 0.5 - (pz * h) as f64];
            let mut to = [x as f64 + 0.5 + (px * h) as f64, z as f64 + 0.5 + (pz * h) as f64];
            if turn(self.angle(from[0], from[1]) - self.angle(to[0], to[1])) > 0. {
                std::mem::swap(&mut from, &mut to);
            }
            let mut v: Vec<Corner> = self.line.iter().copied().filter(|p| p.gate || self.is_end(p) || turn(self.angle(p.x, p.z) - a).abs() > w).collect();
            v.push(Corner { x: from[0], z: from[1], gate: true });
            v.push(Corner { x: to[0], z: to[1], gate: false });
            self.ends.push(to);
            v.sort_by(|p, q| turn(self.angle(p.x, p.z)).total_cmp(&turn(self.angle(q.x, q.z))));
            self.line = v;
            return;
        }
    }
    fn is_end(&self, p: &Corner) -> bool {
        self.ends.contains(&[p.x, p.z])
    }

    // ------------------------------------------------------------ building it
    /// Gatehouses first, so that lamps and trees keep away; returns the way out of each gate.
    pub fn gatehouses(&mut self, t: &mut Draft) -> Vec<[f64; 4]> {
        let mut out = vec![];
        for (i, g) in self.gates.iter_mut().enumerate() {
            let p = t.draw.gate(self.level).turned(&t.g.w.facts, [1, 3, 2, 0][g.side]);
            let [x, y, z] = g.at;
            g.bars.extend(p.bars.iter().map(|q| [x + q[0], y + q[1], z + q[2], q[3]]));
            t.t.lots.push(Lot { scaly: 0, at: g.at, area: [x + p.x0, z + p.z0, x + p.x1, z + p.z1], p });
            let [dx, dz] = D[g.side];
            let front = if self.level == 2 { 4 } else { 2 };
            for o in [3, -3] {
                let (px, pz) = (x + dx * front + dz * o, z + dz * front + dx * o);
                let post = [px, t.floor(px as f64, pz as f64), pz, g.side as i32];
                self.posts.insert(if o > 0 { i } else { self.posts.len() }, post);
            }
            let (cx, cz) = (x as f64 + 0.5, z as f64 + 0.5);
            out.push([cx - (dx * 4) as f64, cz - (dz * 4) as f64, cx + (dx * 22) as f64, cz + (dz * 22) as f64]);
        }
        out
    }
    /// Does the wall stand here?
    pub fn on(&self, x: i32, z: i32) -> bool {
        self.cells.contains(&(x, z))
    }

    pub fn build(&mut self, t: &mut Draft) {
        let n = self.line.len();
        let level = self.level;
        let noise = &t.g.w.n;
        let mut from = vec![0.; n + 1];
        for (i, (a, b)) in self.sides().enumerate() {
            from[i + 1] = from[i] + hypot(b.x - a.x, b.z - a.z);
        }
        let len = from[n].ceil() as usize + 1;
        let mut ground = vec![0; len];
        let mut i = 0;
        for (k, g) in ground.iter_mut().enumerate() {
            while i < n - 1 && from[i + 1] < k as f64 {
                i += 1;
            }
            let (a, b) = (self.line[i], self.line[(i + 1) % n]);
            let u = ((k as f64 - from[i]) / (from[i + 1] - from[i]).max(1e-6)).min(1.);
            *g = t.floor(a.x + (b.x - a.x) * u, a.z + (b.z - a.z) * u);
        }
        let high = [1, 3, 5][level as usize];
        let mut top: Vec<i32> = (0..len).map(|k| (0..5).map(|j| ground[(k + 2 * len + j - 2) % len]).fold(0, i32::max) + high).collect();
        if level > 0 {
            for _ in 0..2 {
                for k in 0..len * 2 {
                    top[k % len] = top[k % len].max(top[(k + len - 1) % len] - 1);
                }
                for k in (1..=len * 2).rev() {
                    top[k % len] = top[k % len].max(top[(k + 1) % len] - 1);
                }
            }
        }
        let s = self.style;
        let id = match s.town {
            "stone town" => [BR_SLATE, BR_STONE],
            "oasis town" => [BR_SAND, BR_CLAY],
            "garden town" => [PLASTER, PLASTER],
            "reed village" | "elder grove" => [BR_MOSSY, COBBLE],
            "camp" => [BR_CLAY, BR_SAND],
            "timber hold" => [COBBLE, BR_SLATE],
            _ => [BR_STONE, COBBLE],
        };
        let garden = s == houses::BLOSSOM;
        let masonry = level == 2 || garden || s == houses::HILL || s == houses::DESERT;
        let reeds = s == houses::FEN;
        let log = if s == houses::PINE {
            LOG_PINE
        } else if s == houses::GROVE {
            LOG_BIRCH
        } else if reeds {
            LOG_PALM
        } else {
            LOG_OAK
        };
        let wide = if level == 2 && !garden { 1.75 } else { 0.72 };
        let reach = if level == 2 && !garden {
            2.75
        } else if garden {
            1.5
        } else if level == 1 && !masonry && !reeds {
            2.3
        } else {
            0.72
        };
        let mut lit: HashSet<usize> = HashSet::new();
        let span = |f: fn(&Corner) -> f64| {
            let l = self.line.iter().map(|p| f(p) as i32);
            l.clone().fold(1 << 30, i32::min) - 4..=l.fold(-(1 << 30), i32::max) + 4
        };
        let (xs, zs) = (span(|p| p.x), span(|p| p.z));
        let mut body: HashMap<Cell, i32> = HashMap::new();
        /// A face of the wall: height of the ground, how far along the line, is it the outer one?
        struct Face(i32, i32, i32, usize, bool);
        let mut skin: Vec<Face> = Vec::new();
        for z in zs {
            for x in xs.clone() {
                let (mut best, mut along, mut seg) = (1e9, 0., 0);
                let (xx, zz) = (x as f64 + 0.5, z as f64 + 0.5);
                for i in 0..n {
                    let (a, b) = (self.line[i], self.line[(i + 1) % n]);
                    let (ex, ez) = (b.x - a.x, b.z - a.z);
                    let l = ex * ex + ez * ez;
                    let u = if l < 1e-6 { 0. } else { (((xx - a.x) * ex + (zz - a.z) * ez) / l).min(1.).max(0.) };
                    let d = hypot(a.x + ex * u - xx, a.z + ez * u - zz);
                    if d < best {
                        (best, along, seg) = (d, from[i] + u * l.sqrt(), i);
                    }
                }
                if best > reach || self.line[seg].gate || self.roads.iter().any(|p| (p[0] - xx).abs() < 2.6 && (p[1] - zz).abs() < 2.6 && hypot(p[0] - xx, p[1] - zz) < 2.6) {
                    continue;
                }
                let (a, b) = (self.line[seg], self.line[(seg + 1) % n]);
                let (ex, ez) = (b.x - a.x, b.z - a.z);
                let out = (ex * (zz - a.z) - ez * (xx - a.x)) * (ex * (self.cz - a.z) - ez * (self.cx - a.x)) < 0.;
                let k = along as usize % len;
                let up = top[k];
                let gy = t.floor(xx, zz);
                let c = t.at(x, z);
                if c[0] < SEA as f64 + 0.8 || c[1] < 1. {
                    continue;
                }
                // side the outer or inner face looks to
                let axis = if ez.abs() > ex.abs() { 0 } else { 2 };
                let side = axis + i32::from((if axis == 0 { self.cx - xx } else { self.cz - zz } > 0.) != out);
                let mut add = |y: i32, v: i32| t.p.add(x, y, z, v, 0);
                if best > wide && !masonry {
                    // sharp things before the palisade, so that whoever comes at night has to come to the gate
                    if out && best > 1.5 && k % 13 > 7 && k > 4 && k + 5 < len {
                        add(gy, at(prop::SPIKES, side, 0));
                    }
                    continue;
                }
                if best > wide {
                    if garden {
                        add(up, sh(ROOF_TEAL, S_SLAB));
                    } else if out && k % 11 < 2 && k > 2 && k + 3 < len {
                        for y in gy - 2..up - 2 {
                            add(y, stone(noise, id, x, y, z));
                        }
                        add(up - 2, sh(id[0], S_SLOPE + (side ^ 1)));
                        body.insert((x, z), up - 2);
                        self.cells.insert((x, z));
                    } else {
                        skin.push(Face(x, z, gy, k, out));
                    }
                    continue;
                }
                self.cells.insert((x, z));
                body.insert((x, z), up);
                if masonry {
                    for y in gy - 2..up {
                        add(
                            y,
                            match (garden, y < gy + 1) {
                                (true, true) => BR_STONE,
                                (true, false) => PLASTER,
                                (false, true) => stone(noise, [id[1], id[0]], x, y, z),
                                (false, false) => stone(noise, id, x, y, z),
                            },
                        );
                    }
                    if garden {
                        add(up, ROOF_TEAL);
                        add(up + 1, sh(ROOF_TEAL, S_SLAB));
                    } else if level == 2 {
                        if out && best > 0.75 {
                            add(up, id[0]);
                            if k / 2 % 2 == 0 {
                                add(up + 1, id[0]);
                            }
                        } else {
                            add(up, AIR);
                            add(up + 1, AIR);
                        }
                    } else if s == houses::DESERT && level == 1 && k / 2 % 2 == 0 {
                        add(up, id[0]);
                    } else {
                        add(up, sh(id[1], S_SLAB));
                    }
                } else {
                    add(gy - 2, COBBLE);
                    add(gy - 1, COBBLE);
                    if level == 0 && !reeds {
                        add(gy, sh(log, S_FENCE));
                        if k % 14 == 7 && lit.insert(k / 14) {
                            add(gy + 1, LANTERN);
                        }
                        continue;
                    }
                    let h = up + i32::from(level > 0 && noise.hash(x, z, 812) < 0.3);
                    let v = match (reeds, k % 7 == 0) {
                        (true, true) => sh(log, S_PILLAR),
                        (true, false) => at(prop::REEDWALL, 3, 0),
                        _ => at(prop::PALISADE, 3, 0),
                    };
                    for y in gy..h {
                        add(y, v);
                    }
                    if !reeds {
                        add(h, at(prop::PALISADE_TOP, 3, 0));
                    }
                }
            }
        }
        // lamps on the inside, ivy on the old stones
        for &Face(x, z, gy, k, out) in &skin {
            if body.contains_key(&(x, z)) {
                continue;
            }
            let Some((d, w)) = (0..4).find_map(|d| body.get(&(x - D[d][0], z - D[d][1])).map(|&w| (d as i32, w))) else { continue };
            if !out && k % 13 == 6 && lit.insert(k / 13) {
                t.p.add(x, gy + 2, z, at(prop::WALL_LAMP, d, 0), 0);
            } else if s != houses::DESERT && s != houses::STEPPE {
                let v = noise.n2(x as f64 * 0.11 + 40., z as f64 * 0.11);
                let h = (v - if s == houses::GROVE || reeds { -0.05 } else { 0.22 }) * 9.;
                let mut y = gy;
                while (y as f64) < (gy as f64 + h).min(w as f64) {
                    t.p.add(x, y, z, at(prop::IVY, d, 0), 0);
                    y += 1;
                }
            }
        }
        // towers and the patrol's way
        for i in 0..n {
            let (p, b) = (self.line[i], self.line[(i + 1) % n]);
            let l = from[i + 1] - from[i];
            let mut d = 0.;
            while !p.gate && d < l {
                let mut x = p.x + (b.x - p.x) * d / l;
                let mut z = p.z + (b.z - p.z) * d / l;
                let q = hypot(x - self.cx, z - self.cz);
                let inside = if level == 2 { 6. } else { 4. };
                x += (self.cx - x) / q * inside;
                z += (self.cz - z) / q * inside;
                let (fx, fz) = (floor(x), floor(z));
                if !t.overlaps(fx, fz, fx, fz, 0.) && t.at(fx, fz)[0] > (SEA + 1) as f64 {
                    self.ring.push([x, t.h(x, z), z]);
                }
                d += 13.;
            }
            let near = p.gate || self.is_end(&p) || self.gates.iter().any(|g| hypot(g.at[0] as f64 - p.x, g.at[2] as f64 - p.z) < 14.);
            if near || level == 0 || level == 1 && i % 2 == 1 {
                continue;
            }
            let (x, z) = (floor(p.x), floor(p.z));
            let gy = t.floor(x as f64, z as f64);
            let c = t.at(x, z);
            if c[0] < SEA as f64 + 1.5 || c[1] < 4. || t.overlaps(x - 3, z - 3, x + 3, z + 3, 0.) {
                continue;
            }
            let o: House = t.draw.turret(level, (top[from[i] as usize % len] - gy).max(4));
            let (dx, dz) = (self.cx - x as f64, self.cz - z as f64);
            let inside = if dx.abs() > dz.abs() {
                if dx > 0. { 3 } else { 1 }
            } else if dz > 0. {
                0
            } else {
                2
            };
            t.t.lots.push(Lot { p: o.turned(&t.g.w.facts, inside), scaly: 0, at: [x, gy, z], area: [x - 3, z - 3, x + 3, z + 3] });
        }
        for &(x, z) in &self.cells {
            t.p.busy(x - 3, z - 3, x + 3, z + 3);
        }
    }
}
