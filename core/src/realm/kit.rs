//! What buildings of realm/ are made with: walls around any union of boxes, roofs that meet in proper valleys, stairs that can be
//! climbed, windows, doors and furniture, and a look inside at the end that clears whatever stands in somebody's way.
//! The origin is the ground in front of the door, a building extends towards -z.
use super::lib as m;
use crate::build::blueprint::Blueprint;
use crate::build::facts::{Facts, at, sh, what};
use crate::build::houses::House;
use crate::build::ids::*;
use crate::java_random::Random;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// What the people of a style build with.
#[derive(Clone, Copy)]
pub struct Palette {
    pub base: i32,
    pub wall: i32,
    pub upper: i32,
    pub post: i32,
    pub trim: i32,
    pub floor: i32,
    pub roof: i32,
    pub edge: i32,
    pub fence: i32,
    pub pane: Pane,
    /// How many blocks a roof rises for one towards the ridge.
    pub pitch: i32,
    pub over: i32,
    /// Timber framing on plain walls.
    pub framed: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Pane {
    /// Two wide with shutters and flower boxes.
    Casement,
    /// Tall and round above.
    Arched,
    Small,
    /// One wide and two high under a pointed stone.
    Lancet,
    /// In pairs.
    Sash,
    Deep,
}

/// How a part of a building is covered.
#[derive(Clone, Copy, PartialEq)]
pub enum Top {
    /// The ridge runs along x or z.
    AlongX,
    AlongZ,
    Hip,
    /// Rises towards -z, +z, -x or +x only.
    Lean(i32),
    /// A terrace with a parapet.
    Flat,
    None,
}
/// A box of a building. Boxes may overlap: where they do the higher one wins.
#[derive(Clone, Copy)]
pub struct Part {
    pub x: [i32; 2],
    pub z: [i32; 2],
    pub floors: i32,
    pub top: Top,
    /// Upper floors reach this far over the front.
    pub jetty: i32,
    /// How much steeper the front (or the +x side) is than the back: 0 the same.
    pub skew: i32,
}
impl Part {
    pub fn new(x0: i32, x1: i32, z0: i32, z1: i32, floors: i32, top: Top) -> Part {
        Part { x: [x0, x1], z: [z0, z1], floors, top, jetty: 0, skew: 0 }
    }
    pub fn jetty(self, jetty: i32) -> Part {
        Part { jetty, ..self }
    }
    pub fn skew(self, skew: i32) -> Part {
        Part { skew, ..self }
    }
    fn covers(&self, x: i32, z: i32, k: i32) -> bool {
        k < self.floors && x >= self.x[0] && x <= self.x[1] && z >= self.z[0] && z <= self.z[1] + if k > 0 { self.jetty } else { 0 }
    }
    fn front(&self) -> i32 {
        self.z[1] + if self.floors > 1 { self.jetty } else { 0 }
    }
}

const R: i32 = 64;
const LOW: i32 = -14;
const TALL: i32 = 78;
const W: usize = (2 * R) as usize;
const FREE: i32 = -1;
/// Everything that may be moved out of the way.
type Place = [i32; 3];
const SIDE: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];

pub struct Kit<'a> {
    pub f: &'a Facts,
    pub r: Random,
    pub p: Palette,
    /// The colours of the state.
    pub dye: [i32; 2],
    v: Vec<i32>,
    span: [i32; 6],
    pub parts: Vec<Part>,
    /// Height of a floor.
    pub s: i32,
    pub h: House,
    soft: HashSet<Place>,
    /// Places somebody has to reach.
    pub goals: Vec<Place>,
    pub rooms: i32,
    roofed: HashMap<(i32, i32), i32>,
}

impl<'a> Kit<'a> {
    pub fn new(f: &'a Facts, p: Palette, r: Random, dye: [i32; 2], job: Job) -> Kit<'a> {
        Kit { f, r, p, dye, v: vec![FREE; W * W * TALL as usize], span: [99, -99, 99, -99, 99, -99], parts: vec![], s: 4, h: House::new(job), soft: HashSet::new(), goals: vec![], rooms: 0, roofed: HashMap::new() }
    }
    fn i(x: i32, y: i32, z: i32) -> Option<usize> {
        let (a, b, c) = (x + R, y - LOW, z + 2 * R - 20);
        (a >= 0 && b >= 0 && c >= 0 && a < 2 * R && b < TALL && c < 2 * R).then(|| (b as usize) + TALL as usize * (a as usize + W * c as usize))
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, v: i32) {
        if let Some(i) = Self::i(x, y, z) {
            self.v[i] = if (LIB0..IDS).contains(&v) { self.f.form(v, S_CUBE) } else { v };
            let s = &mut self.span;
            *s = [s[0].min(x), s[1].max(x), s[2].min(y), s[3].max(y), s[4].min(z), s[5].max(z)];
            self.soft.remove(&[x, y, z]);
        }
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        Self::i(x, y, z).map_or(FREE, |i| self.v[i])
    }
    pub fn empty(&self, x: i32, y: i32, z: i32) -> bool {
        matches!(self.get(x, y, z), FREE | AIR)
    }
    pub fn fill(&mut self, a: Place, b: Place, v: i32) {
        for z in a[2]..=b[2] {
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    self.set(x, y, z, v);
                }
            }
        }
    }
    /// A material in a shape; what the library has no shape for becomes the next best one.
    pub fn sh(&self, id: i32, s: i32) -> i32 {
        if (LIB0..IDS).contains(&id) {
            let s = match s {
                S_CORNER..S_VALLEY => S_SLAB,
                S_VALLEY..S_SLOPE_TOP => S_CUBE,
                S_PILLAR | S_FENCE => return sh(if id == m::GOTHIC_ASHLAR || id == m::POLISHED_LIMESTONE { BR_STONE } else { LOG_OAK }, s),
                _ if s > S_SLOPE_TOP => S_CUBE,
                _ => s,
            };
            return self.f.form(id, s);
        }
        sh(id, s)
    }
    pub fn any<T: Copy>(&mut self, l: &[T]) -> T {
        l[self.r.index(l.len() as i32) as usize]
    }
    pub fn one_in(&mut self, n: i32) -> bool {
        self.r.index(n) == 0
    }
    pub fn colour(&mut self) -> i32 {
        match self.r.index(5) {
            0 => self.dye[1],
            1 => [0, 1, 2, 4, 6, 8][self.r.index(6) as usize],
            _ => self.dye[0],
        }
    }
    /// Furniture: may be taken away again when it is in the way.
    pub fn put(&mut self, id: i32, x: i32, y: i32, z: i32, side: i32) {
        let v = if self.f.prop(id) { at(id, side, self.colour()) } else if id >= LIB0 { self.f.form(id, S_CUBE) } else { id };
        self.set(x, y, z, v);
        self.soft.insert([x, y, z]);
        if id == SHELF && self.empty(x, y + 1, z) {
            let up = if self.one_in(4) { LANTERN } else { SHELF };
            self.set(x, y + 1, z, up);
            self.soft.insert([x, y + 1, z]);
        }
        if matches!(id, prop::TABLE | prop::CRATE) || id == prop::BARREL && self.one_in(3) {
            let up = match self.r.index(6) {
                0 | 1 => at(prop::CANDLES, side, 0),
                2 => at(prop::VASES, side, self.dye[0]),
                3 => LANTERN,
                _ => return,
            };
            if self.empty(x, y + 1, z) {
                self.set(x, y + 1, z, up);
                self.soft.insert([x, y + 1, z]);
            }
        }
    }
    pub fn thing(&mut self, id: i32, x: i32, y: i32, z: i32, side: i32, dye: i32) {
        self.set(x, y, z, at(id, side, dye));
    }

    // ------------------------------------------------------------ walls and floors
    pub fn inside(&self, x: i32, z: i32, k: i32) -> bool {
        self.parts.iter().any(|p| p.covers(x, z, k))
    }
    /// Is this a wall of floor k?
    pub fn walled(&self, x: i32, z: i32, k: i32) -> bool {
        self.inside(x, z, k) && (-1..=1).any(|i| (-1..=1).any(|j| !self.inside(x + i, z + j, k)))
    }
    fn corner(&self, x: i32, z: i32, k: i32) -> bool {
        let o = |i: i32, j: i32| !self.inside(x + i, z + j, k);
        (o(-1, 0) || o(1, 0)) && (o(0, -1) || o(0, 1))
    }
    /// Walls, floors and roofs of all parts.
    pub fn shell(&mut self) {
        let p = self.p;
        let most = self.parts.iter().map(|q| q.floors).max().unwrap_or(0);
        let [x0, x1] = [self.parts.iter().map(|q| q.x[0]).min().unwrap(), self.parts.iter().map(|q| q.x[1]).max().unwrap()];
        let [z0, z1] = [self.parts.iter().map(|q| q.z[0]).min().unwrap(), self.parts.iter().map(|q| q.front()).max().unwrap()];
        for k in 0..most {
            let y = k * self.s;
            for z in z0..=z1 {
                for x in x0..=x1 {
                    if !self.inside(x, z, k) {
                        continue;
                    }
                    let wall = self.walled(x, z, k);
                    let post = wall && self.corner(x, z, k);
                    // a floor over nothing is held by beams
                    self.set(x, y - 1, z, if wall { if k == 0 { p.base } else { p.post } } else { p.floor });
                    for h in 0..self.s - 1 {
                        let v = if post { p.post } else if !wall { AIR } else if k == 0 && h == 0 { p.base } else if k == 0 { p.wall } else { p.upper };
                        self.set(x, y + h, z, v);
                    }
                }
            }
        }
        self.roofs();
        self.close();
    }
    /// Where a wing meets a higher one, its roof cuts into the wall or the gable behind: closes whatever is open to the outside. Doors and
    /// windows come later. A tower without a roof of its own gets one later too: what is in it counts as inside.
    fn close(&mut self) {
        let mut cover = std::collections::BTreeMap::new();
        for q in &self.parts {
            for x in q.x[0]..=q.x[1] {
                for z in q.z[0]..=q.front() {
                    let bare = matches!(q.top, Top::None);
                    if let Some(h) = if bare { Some(q.floors * self.s - 1) } else { self.rise(q, x, z) } {
                        let c = cover.entry((x, z)).or_insert((h, bare));
                        *c = (h, bare).max(*c);
                    }
                }
            }
        }
        for (&(x, z), &(top, bare)) in &cover {
            for y in 0..=top {
                if self.empty(x, y, z) && (y == top && !bare || SIDE.iter().any(|d| cover.get(&(x + d[0], z + d[1])).is_none_or(|&(c, _)| y > c) && self.empty(x + d[0], y, z + d[1]))) {
                    self.set(x, y, z, if y == top { self.p.roof } else { self.p.upper });
                }
            }
        }
    }
    /// Height of the roof of a part over a column.
    fn rise(&self, q: &Part, x: i32, z: i32) -> Option<i32> {
        let y = q.floors * self.s - 1;
        let (z0, z1) = (q.z[0], q.front());
        let (a, b, c, d) = (x - q.x[0], q.x[1] - x, z - z0, z1 - z);
        let o = self.p.over;
        let n = self.p.pitch;
        // eaves never come lower than a head
        let up = |d: i32, n: i32| if d < 0 { -1 } else { d * n };
        let two = |lo: i32, hi: i32, skew: i32| up(lo, (n - skew).max(1)).min(up(hi, n + skew));
        let h = match q.top {
            Top::None => return None,
            Top::Flat => {
                if a.min(b).min(c).min(d) < 0 {
                    return None;
                }
                0
            }
            Top::AlongX => {
                if a.min(b) < -1 || c.min(d) < -o {
                    return None;
                }
                two(c, d, q.skew)
            }
            Top::AlongZ => {
                if c.min(d) < -1 || a.min(b) < -o {
                    return None;
                }
                two(a, b, q.skew)
            }
            Top::Hip => {
                if a.min(b).min(c).min(d) < -o {
                    return None;
                }
                up(a.min(b).min(c).min(d), n)
            }
            Top::Lean(s) => {
                let (u, low, high) = match s {
                    0 => (b, a.min(c).min(d), -1),
                    1 => (a, b.min(c).min(d), -1),
                    2 => (d, a.min(b).min(c), -1),
                    _ => (c, a.min(b).min(d), -1),
                };
                if low < high || u < -1 {
                    return None;
                }
                return Some(y - 1 + (u + 1) / 2);
            }
        };
        Some(y + h)
    }
    fn holds(&self, q: &Part, x: i32, z: i32) -> bool {
        x >= q.x[0] && x <= q.x[1] && z >= q.z[0] && z <= q.front()
    }
    fn roofs(&mut self) {
        let p = self.p;
        let parts = self.parts.clone();
        for (n, q) in parts.iter().enumerate() {
            let y0 = q.floors * self.s - 1;
            let o = p.over.max(1) + 1;
            for z in q.z[0] - o..=q.front() + o {
                for x in q.x[0] - o..=q.x[1] + o {
                    let Some(h) = self.rise(q, x, z) else { continue };
                    let own = self.holds(q, x, z);
                    // another part rises higher here
                    if parts.iter().enumerate().any(|(i, t)| i != n && self.holds(t, x, z) && self.rise(t, x, z).map_or(t.floors * self.s, |g| if g == h { if i < n { h + 1 } else { h - 1 } } else { g }) > h) {
                        continue;
                    }
                    if q.top == Top::Flat {
                        let rim = self.walled(x, z, q.floors - 1);
                        self.set(x, h, z, if rim { p.post } else { p.floor });
                        continue;
                    }
                    if own {
                        // the wall goes up to the roof at the gables
                        let wall = self.walled(x, z, q.floors - 1);
                        for y in y0..h {
                            self.set(x, y, z, if wall { p.upper } else { AIR });
                        }
                    }
                    let level = |i: i32, j: i32| {
                        let mut g = self.rise(q, x + i, z + j).unwrap_or(h - 1);
                        for t in parts.iter() {
                            if (self.holds(t, x + i, z + j) || own && self.rise(t, x + i, z + j).is_some())
                                && let Some(a) = self.rise(t, x + i, z + j)
                                && t.top != Top::Flat
                            {
                                g = g.max(a);
                            } else if self.holds(t, x + i, z + j) && t.floors > q.floors {
                                g = g.max(h);
                            }
                        }
                        if self.rise(q, x + i, z + j).is_none() && g < h { h } else { g }
                    };
                    let low = [level(-1, 0), level(1, 0), level(0, -1), level(0, 1)].into_iter().min().unwrap();
                    let (lw, le, ln, ls) = (level(-1, 0) < h, level(1, 0) < h, level(0, -1) < h, level(0, 1) < h);
                    let lean = matches!(q.top, Top::Lean(_));
                    let s = if lw && le || ln && ls {
                        S_SLAB
                    } else if lw && ln {
                        S_CORNER
                    } else if le && ln {
                        S_CORNER + 1
                    } else if le && ls {
                        S_CORNER + 2
                    } else if lw && ls {
                        S_CORNER + 3
                    } else if lw {
                        S_SLOPE
                    } else if le {
                        S_SLOPE + 1
                    } else if ln {
                        S_SLOPE + 2
                    } else if ls {
                        S_SLOPE + 3
                    } else if level(-1, -1) < h {
                        S_VALLEY
                    } else if level(1, -1) < h {
                        S_VALLEY + 1
                    } else if level(1, 1) < h {
                        S_VALLEY + 2
                    } else if level(-1, 1) < h {
                        S_VALLEY + 3
                    } else {
                        S_SLAB
                    };
                    let s = if lean && s != S_SLAB { S_SLAB_TOP } else { s };
                    let rim = match q.top {
                        Top::AlongX => x < q.x[0] || x > q.x[1],
                        Top::AlongZ => z < q.z[0] || z > q.front(),
                        _ => false,
                    };
                    let mat = if rim { p.edge } else { p.roof };
                    let v = self.sh(mat, s);
                    self.set(x, h, z, v);
                    self.roofed.insert((x, z), h);
                    if p.pitch > 1 && !lean && s != S_VALLEY && h > y0 {
                        for y in (low + 1).max(h - 3)..h {
                            self.set(x, y, z, mat);
                        }
                    }
                }
            }
        }
        // parapets come last, so that no neighbour's roof cuts them
        for q in parts.iter().filter(|q| q.top == Top::Flat) {
            let y = q.floors * self.s;
            for z in q.z[0]..=q.front() {
                for x in q.x[0]..=q.x[1] {
                    if self.walled(x, z, q.floors - 1) && self.empty(x, y, z) && !self.inside(x, z, q.floors) {
                        let v = if self.corner(x, z, q.floors - 1) { p.post } else if x + z & 1 == 0 { self.sh(p.trim, S_SLAB) } else { p.trim };
                        self.set(x, y, z, v);
                    }
                }
            }
        }
    }
    /// The top of the roof over a column.
    pub fn ridge(&self, x: i32, z: i32) -> Option<i32> {
        self.roofed.get(&(x, z)).copied()
    }
    /// The highest place of the roof.
    pub fn peak(&self) -> [i32; 3] {
        let mut l: Vec<_> = self.roofed.iter().map(|(k, &h)| [-h, k.1.abs(), k.0, k.1]).collect();
        l.sort();
        l.first().map_or([0, 0, 0], |q| [q[2], -q[0], q[3]])
    }

    // ------------------------------------------------------------ openings
    /// Outer walls of floor k that are flat and have a room behind them: place and side.
    pub fn faces(&self, k: i32) -> Vec<(i32, i32, i32)> {
        let mut l = vec![];
        let (x0, x1, z0, z1) = (self.span[0], self.span[1], self.span[4], self.span[5]);
        for side in 0..4 {
            let [dx, dz] = SIDE[side as usize];
            for a in x0.min(z0)..=x1.max(z1) {
                for b in x0.min(z0)..=x1.max(z1) {
                    let (x, z) = if side < 2 { (a, b) } else { (b, a) };
                    let o = |i: i32, j: i32| self.inside(x + i, z + j, k);
                    if o(0, 0) && !o(dx, dz) && o(-dx, -dz) && !self.walled(x - dx, z - dz, k) && !self.corner(x, z, k) {
                        l.push((x, z, side));
                    }
                }
            }
        }
        l
    }
    /// Windows in every free stretch of wall.
    pub fn windows(&mut self) {
        let most = self.parts.iter().map(|q| q.floors).max().unwrap_or(0);
        for k in 0..most {
            let l = self.faces(k);
            let mut i = 0;
            while i < l.len() {
                let mut j = i;
                while j + 1 < l.len() && l[j + 1].2 == l[i].2 && (l[j + 1].0 - l[j].0).abs() + (l[j + 1].1 - l[j].1).abs() == 1 {
                    j += 1;
                }
                self.row(&l[i..=j], k);
                i = j + 1;
            }
        }
    }
    fn row(&mut self, l: &[(i32, i32, i32)], k: i32) {
        let n = l.len() as i32;
        let (wide, step) = match self.p.pane {
            Pane::Casement => (2, 4),
            Pane::Arched => (1, 3),
            Pane::Small | Pane::Deep => (1, 4),
            Pane::Lancet => (1, 3),
            Pane::Sash => (2, 5),
        };
        let wide = if n < 4 { 1 } else { wide };
        let count = (n / step).max(i32::from(n >= wide));
        for q in 0..count {
            let from = ((2 * q + 1) * n - count * wide) / (2 * count);
            self.window(&l[from.max(0) as usize..((from + wide).min(n)) as usize], k);
        }
    }
    fn window(&mut self, l: &[(i32, i32, i32)], k: i32) {
        let y = k * self.s;
        let high = match self.p.pane {
            Pane::Lancet | Pane::Arched => 2,
            Pane::Sash if k == 0 => 2,
            _ => 1,
        };
        for &(x, z, side) in l {
            let [dx, dz] = SIDE[side as usize];
            if (0..self.s - 1).any(|h| self.get(x, y + h, z) & 255 == DOOR || !self.empty(x + dx, y + h, z + dz) && !self.f.prop(self.get(x + dx, y + h, z + dz)))
                || SIDE.iter().any(|d| self.get(x + d[0], y, z + d[1]) & 255 == DOOR)
                || self.get(x, y, z) == AIR
            {
                return;
            }
        }
        let mood = self.r.index(4);
        for (n, &(x, z, side)) in l.iter().enumerate() {
            let [dx, dz] = SIDE[side as usize];
            for h in 0..high {
                self.set(x, y + 1 + h, z, sh(GLASS, if side < 2 { S_PANEL_Z } else { S_PANEL_X }));
            }
            let out = (x + dx, z + dz);
            match self.p.pane {
                Pane::Casement if self.empty(out.0, y + 1, out.1) => {
                    let box_ = k > 0 && mood < 3 || mood == 0;
                    let v = if box_ { at(prop::WINDOWBOX, side, [1, 3, 8, 10][self.r.index(4) as usize]) } else { at(prop::SHUTTERS, side, self.dye[0]) };
                    self.set(out.0, y + 1, out.1, v);
                }
                Pane::Small if self.empty(out.0, y + 1, out.1) && mood < 2 => {
                    self.set(out.0, y + 1, out.1, at(prop::SHUTTERS, side, 11));
                }
                Pane::Arched => {
                    let v = self.sh(self.p.trim, S_SLAB_TOP);
                    if self.empty(out.0, y + 3, out.1) && self.s > 4 {
                        self.set(out.0, y + 3, out.1, v);
                    }
                }
                Pane::Sash if n == 0 && k > 0 && mood == 0 && self.empty(out.0, y + 1, out.1) => {
                    self.set(out.0, y + 1, out.1, at(prop::WINDOWBOX, side, 2));
                }
                Pane::Deep if self.empty(out.0, y, out.1) => {
                    if k > 0 {
                        self.set(out.0, y + 1, out.1, at(prop::SHUTTERS, side, self.dye[1]));
                    }
                }
                _ => (),
            }
        }
    }
    /// A door in the wall at x, z that looks to a side, with a free step in front of it.
    pub fn door(&mut self, x: i32, z: i32, side: i32) {
        self.door_at(x, 0, z, side);
    }
    pub fn door_at(&mut self, x: i32, y: i32, z: i32, side: i32) {
        self.set(x, y, z, DOOR | side << 8);
        self.set(x, y + 1, z, DOOR | (side | 8) << 8);
        let [dx, dz] = SIDE[side as usize];
        for h in 0..2 {
            if self.get(x + dx, y + h, z + dz) != FREE || y > 0 {
                self.set(x + dx, y + h, z + dz, AIR);
            }
        }
    }
    /// A partition from one cell to another with an opening.
    pub fn split(&mut self, a: [i32; 2], b: [i32; 2], k: i32, gap: i32) {
        let y = k * self.s;
        let v = self.p.upper;
        for x in a[0]..=b[0] {
            for z in a[1]..=b[1] {
                let open = (if a[0] == b[0] { z } else { x }) == gap;
                for h in 0..self.s - 1 {
                    if self.empty(x, y + h, z) {
                        self.set(x, y + h, z, if open && h < 2 { AIR } else { v });
                    }
                }
            }
        }
    }
    /// Steps from floor k to the next, starting at x, z and going to a side. They need s cells, and the same place free above.
    pub fn stairs(&mut self, x: i32, z: i32, side: i32, k: i32) {
        let [dx, dz] = SIDE[side as usize];
        let rise = [1, 0, 3, 2][side as usize];
        let y = k * self.s;
        let mat = if self.p.floor >= LIB0 { P_OAK } else { self.p.floor };
        for i in 0..self.s {
            let (a, b) = (x + dx * i, z + dz * i);
            for h in 0..i {
                self.set(a, y + h, b, mat);
            }
            self.set(a, y + i, b, sh(mat, S_STAIR + rise));
            for h in i + 1..i + 4 {
                if h < self.s + 3 {
                    self.set(a, y + h, b, AIR);
                }
            }
        }
        // a rail beside the opening above, on the side where the room is
        let (px, pz) = (dz.abs(), dx.abs());
        for i in 0..self.s - 1 {
            for e in [-1, 1] {
                let (a, b) = (x + dx * i + px * e, z + dz * i + pz * e);
                if self.inside(a, b, k + 1) && !self.walled(a, b, k + 1) && self.empty(a, y + self.s, b) && !self.empty(a, y + self.s - 1, b) {
                    let s = if px != 0 { if e > 0 { 0 } else { 1 } } else if e > 0 { 2 } else { 3 };
                    self.thing(prop::RAILING, a, y + self.s, b, s, 0);
                }
            }
        }
        let (a, b) = (x - dx, z - dz);
        self.goals.push([a, y, b]);
        self.goals.push([x + dx * self.s, y + self.s, z + dz * self.s]);
    }

    // ------------------------------------------------------------ furniture
    /// Along the walls of the room between these inner cells: the things of the list one after the other, wide ones with room to spare.
    pub fn furnish(&mut self, [x0, x1, z0, z1]: [i32; 4], y: i32, l: &[i32]) {
        self.rooms += 1;
        let mut places = vec![];
        for x in x0..=x1 {
            places.push((x, z0, 3));
            places.push((x, z1, 2));
        }
        for z in z0 + 1..z1 {
            places.push((x0, z, 1));
            places.push((x1, z, 0));
        }
        self.r.shuffle(&mut places);
        for &id in l {
            let wide = home::WIDE.contains(&id);
            let tall = id == SHELF || matches!(id, home::HONEYCOMB_HUTCH | home::PANTRY_CUPBOARD | home::VESPER_WARDROBE | home::APOTHECARY_DRAWERS | home::RAVEN_BUREAU | prop::LOOM | prop::RACK);
            let found = places.iter().position(|&(x, z, side)| {
                let [dx, dz] = SIDE[side as usize];
                let back = self.get(x - dx, y + 1, z - dz);
                let solid = !self.empty(x - dx, y, z - dz) && self.get(x - dx, y, z - dz) & 255 != DOOR && !self.f.prop(self.get(x - dx, y, z - dz));
                let free = |i: i32, j: i32| self.empty(x + i, y, z + j) && !self.blocked(x + i, y, z + j);
                solid && free(0, 0) && self.empty(x + dx, y, z + dz) && self.f.full(self.get(x, y - 1, z).max(0)) && (!tall || back & 255 != GLASS) && (!wide || free(dz, dx) && free(-dz, -dx) && self.keep(x + dz, y, z + dx) && self.keep(x - dz, y, z - dx))
            });
            if let Some(i) = found {
                let (x, z, side) = places.remove(i);
                self.put(id, x, y, z, side);
                if wide {
                    let [dx, dz] = SIDE[side as usize];
                    places.retain(|q| !(q.0 - x == dz && q.1 - z == dx || q.0 - x == -dz && q.1 - z == -dx));
                }
            }
        }
    }
    fn keep(&self, x: i32, y: i32, z: i32) -> bool {
        self.empty(x, y, z)
    }
    /// Next to a doorway or at the foot of stairs nothing may stand.
    fn blocked(&self, x: i32, y: i32, z: i32) -> bool {
        self.goals.contains(&[x, y, z])
            || SIDE.iter().any(|d| {
                let (a, b) = (x + d[0], z + d[1]);
                let v = self.get(a, y, b);
                let k = y / self.s;
                v & 255 == DOOR && v != FREE || self.f.shape(v.max(0)) >= S_STAIR && self.f.shape(v.max(0)) < S_SLOPE || v == AIR && {
                    // an opening in a wall: solid on both sides of it
                    let wall = |i: i32, j: i32| !self.empty(a + i, y + 1, b + j) && !self.f.prop(self.get(a + i, y + 1, b + j));
                    (wall(1, 0) && wall(-1, 0) || wall(0, 1) && wall(0, -1)) && !self.walled(a, b, k)
                }
            })
    }
    /// A table with chairs in the middle of a room.
    pub fn table(&mut self, x: i32, y: i32, z: i32, long: i32) {
        for i in 0..long {
            if self.empty(x + i, y, z) {
                self.put(prop::TABLE, x + i, y, z, 3);
            }
            for (d, side) in [(-1, 3), (1, 2)] {
                if self.empty(x + i, y, z + d) && !self.blocked(x + i, y, z + d) {
                    self.put(prop::CHAIR, x + i, y, z + d, side);
                }
            }
        }
    }
    pub fn rug(&mut self, x: i32, y: i32, z: i32) {
        if self.empty(x, y, z) {
            self.put(prop::RUG, x, y, z, 3);
        }
    }
    /// A lamp under the ceiling.
    pub fn lamp(&mut self, x: i32, y: i32, z: i32) {
        if self.empty(x, y, z) {
            self.set(x, y, z, LANTERN);
        }
    }
    /// A place to sleep against a wall, with a place to get up beside it.
    pub fn bed(&mut self, [x0, x1, z0, z1]: [i32; 4], y: i32, who: Job) -> bool {
        let mut l = vec![];
        for z in z0..=z1 {
            for x in x0..=x1 {
                let edge = i32::from(x == x0 || x == x1) + i32::from(z == z0 || z == z1);
                if edge > 0 {
                    l.push((2 - edge, x, z));
                }
            }
        }
        l.sort();
        for (_, x, z) in l {
            if !self.empty(x, y, z) || self.blocked(x, y, z) || !self.f.full(self.get(x, y - 1, z).max(0)) {
                continue;
            }
            for side in [1, 0, 3, 2] {
                let [dx, dz] = SIDE[side as usize];
                let (a, b) = (x + dx, z + dz);
                if a < x0 || a > x1 || b < z0 || b > z1 || !self.empty(a, y, b) || !self.empty(a, y + 1, b) || !self.f.full(self.get(a, y - 1, b).max(0)) {
                    continue;
                }
                self.set(x, y, z, BED);
                self.h.beds.push([a, y, b, side]);
                self.h.folk.push(who);
                self.goals.push([a, y, b]);
                return true;
            }
        }
        false
    }
    /// Where the keeper works: a thing against the back wall of a room, or wherever there is room for it.
    pub fn station(&mut self, [x0, x1, z0, z1]: [i32; 4], y: i32, id: i32) -> bool {
        let mid = (x0 + x1) / 2;
        let mut l = vec![];
        for x in x0..=x1 {
            l.push(((x - mid).abs(), x, z0, 3));
            l.push((20 + (x - mid).abs(), x, z1, 2));
        }
        for z in z0 + 1..z1 {
            l.push((10 + (z - z0), x0, z, 1));
            l.push((10 + (z - z0), x1, z, 0));
        }
        l.sort();
        for (_, x, z, side) in l {
            let [dx, dz] = SIDE[side as usize];
            if self.empty(x, y, z) && !self.blocked(x, y, z) && self.empty(x + dx, y, z + dz) && self.empty(x + dx, y + 1, z + dz) && !self.empty(x - dx, y, z - dz) {
                self.put(id, x, y, z, side);
                self.soft.remove(&[x, y, z]);
                self.h.work = Some([x + dx, y, z + dz, [1, 0, 3, 2][side as usize]]);
                self.goals.push([x + dx, y, z + dz]);
                return true;
            }
        }
        false
    }
    /// A chimney on an outer wall, from the ground to over the roof.
    pub fn chimney(&mut self) {
        let l: Vec<_> = self.faces(0).into_iter().filter(|q| q.2 != 3).collect();
        for _ in 0..12 {
            if l.is_empty() {
                return;
            }
            let (x, z, side) = l[self.r.index(l.len() as i32) as usize];
            let [dx, dz] = SIDE[side as usize];
            let (a, b) = (x + dx, z + dz);
            if self.get(x, 1, z) & 255 == GLASS || !self.empty(a, 0, b) || self.get(x, 0, z) & 255 == DOOR {
                continue;
            }
            let near = (-2..=2).flat_map(|i| (-2..=2).filter_map(move |j| Some((i, j)))).filter_map(|(i, j)| self.ridge(a + i, b + j)).max().unwrap_or(4);
            let top = near + 2;
            let st = if self.p.base >= LIB0 { COBBLE } else { self.p.base };
            for y in -1..=top {
                self.set(a, y, b, if y > near { BR_CLAY } else { st });
            }
            self.thing(prop::CHIMNEYPOT, a, top + 1, b, 3, 0);
            self.h.smoke.push([a, top + 1, b, 3]);
            return;
        }
    }

    // ------------------------------------------------------------ the end
    /// Height of the floor for somebody who stands in a cell, or None.
    fn stand(&self, x: i32, y: i32, z: i32, soft: bool) -> Option<i32> {
        let v = |h: i32| self.get(x, h, z);
        let open = |h: i32| {
            let q = v(h);
            q == FREE || matches!(self.f.k(q), K_AIR | K_PLANT) || q & 255 == DOOR || q & 255 == LADDER || self.f.prop(q) && !self.f.solid(q) || soft && self.soft.contains(&[x, h, z])
        };
        let s = if v(y) == FREE { 0 } else { self.f.shape(v(y)) };
        if v(y) != FREE && v(y) & 255 != DOOR && !self.f.prop(v(y)) && (S_STAIR..S_PILLAR).contains(&s) && self.f.k(v(y)) != K_AIR {
            return (open(y + 1) && open(y + 2)).then_some(y);
        }
        if !open(y) || !open(y + 1) {
            return None;
        }
        let under = v(y - 1);
        if under == FREE {
            return (y == 0).then_some(y);
        }
        let s = self.f.shape(under);
        (!open(y - 1) && !self.f.prop(under) && !self.soft.contains(&[x, y - 1, z]) && s != S_FENCE || (S_STAIR..S_PILLAR).contains(&s) && self.f.k(under) != K_AIR && !self.f.prop(under)).then_some(y)
    }
    /// Ways from the door to everywhere. Gives the last step to every place that can be reached; price for what has to be moved.
    fn ways(&self, soft: bool) -> HashMap<Place, (i32, Place)> {
        let mut seen: HashMap<Place, (i32, Place)> = HashMap::new();
        let mut open = BinaryHeap::new();
        let start = [0, 0, 0];
        seen.insert(start, (0, start));
        open.push((0, start));
        let s = self.span;
        while let Some((c, p)) = open.pop() {
            if -c > seen[&p].0 {
                continue;
            }
            for d in SIDE {
                let (x, z) = (p[0] + d[0], p[2] + d[1]);
                if x < s[0] - 3 || x > s[1] + 3 || z < s[4] - 3 || z > s[5] + 4 {
                    continue;
                }
                for dy in [0, 1, -1] {
                    let y = p[1] + dy;
                    if dy > 0 && !self.clear(p[0], p[1] + 2, p[2], soft) {
                        continue;
                    }
                    let Some(y) = self.stand(x, y, z, soft) else { continue };
                    if dy < 0 && !self.clear(x, y + 2, z, soft) {
                        continue;
                    }
                    let moved = i32::from(soft && (self.soft.contains(&[x, y, z]) || self.soft.contains(&[x, y + 1, z])));
                    let cost = -c + 1 + moved * 12;
                    if seen.get(&[x, y, z]).is_none_or(|o| cost < o.0) {
                        seen.insert([x, y, z], (cost, p));
                        open.push((-cost, [x, y, z]));
                    }
                    break;
                }
            }
        }
        seen
    }
    fn clear(&self, x: i32, y: i32, z: i32, soft: bool) -> bool {
        let q = self.get(x, y, z);
        q == FREE || matches!(self.f.k(q), K_AIR | K_PLANT) || self.f.prop(q) && !self.f.solid(q) || soft && self.soft.contains(&[x, y, z])
    }
    /// Can everybody get everywhere? Moves furniture that is in the way and leaves out beds nobody can reach.
    pub fn check(&mut self) -> bool {
        let mut good = true;
        for turn in 0..2 {
            let ways = self.ways(false);
            let lost: Vec<Place> = self.goals.iter().copied().filter(|g| !ways.contains_key(g)).collect();
            if lost.is_empty() {
                return true;
            }
            if turn == 1 {
                good = false;
                if std::env::var_os("REALM_TALK").is_some() {
                    println!("{:?}: no way to {lost:?}", self.h.job);
                }
                break;
            }
            let ways = self.ways(true);
            for g in lost {
                let mut p = g;
                while let Some(&(_, from)) = ways.get(&p) {
                    for y in p[1]..p[1] + 3 {
                        let q = [p[0], y, p[2]];
                        if self.soft.remove(&q) {
                            self.set(q[0], y, q[2], AIR);
                        }
                    }
                    if from == p {
                        break;
                    }
                    p = from;
                }
            }
        }
        good
    }
    /// Hands the building over, seen from its door.
    pub fn done(mut self, margin: i32) -> House {
        let good = self.check() && self.h.sound;
        self.places();
        self.frame();
        let mut b = Blueprint::default();
        let s = self.span;
        // where the ground lies higher than a floor it has to go, also under roofs without walls
        for z in s[4]..=s[5] {
            for x in s[0]..=s[1] {
                if !matches!(self.get(x, -1, z), FREE | AIR) {
                    for y in 0..4 {
                        if self.get(x, y, z) == FREE {
                            self.set(x, y, z, AIR);
                        }
                    }
                }
            }
        }
        for z in s[4]..=s[5] {
            for x in s[0]..=s[1] {
                for y in s[2]..=s[3] {
                    let v = self.get(x, y, z);
                    if v != FREE {
                        b.cells.push([x, y, z, v]);
                    }
                }
            }
        }
        let mut h = self.h;
        h.b = b;
        let low: Vec<&[i32; 4]> = h.b.cells.iter().filter(|c| c[1] <= 1).collect();
        let edge = |i: usize, least: bool| low.iter().map(|c| c[i]).fold(0, |a, v| if least { a.min(v) } else { a.max(v) });
        (h.x0, h.x1, h.z0, h.z1) = (edge(0, true) - margin, edge(0, false) + margin, edge(2, true) - margin, edge(2, false).max(1));
        h.rooms = self.rooms;
        h.sound = good;
        h
    }
    /// Gives everybody but the keeper something of their own to do, by the furniture that is there. The first place is the keeper's.
    fn places(&mut self) {
        let ways = self.ways(false);
        let mut l: Vec<Place> = self.soft.iter().copied().collect();
        l.sort_by_key(|q| (q[1], (q[0] * 31 + q[2] * 17).rem_euclid(13), q[0], q[2]));
        let mut used: Vec<[i32; 4]> = self.h.work.into_iter().collect();
        used.extend(&self.h.posts);
        let mut own = std::mem::take(&mut self.h.posts).into_iter();
        for i in 0..self.h.folk.len() {
            let post = if i == 0 && self.h.work.is_some() {
                self.h.work
            } else if self.h.folk[i] == Job::Guard && let Some(q) = own.next() {
                Some(q)
            } else {
                l.iter().find_map(|&[x, y, z]| {
                    if !self.f.prop(self.get(x, y, z)) && !matches!(self.get(x, y, z) & 255, SHELF | CHEST | FURNACE | BENCH) || (y % self.s) != 0 {
                        return None;
                    }
                    (0..4).find_map(|side| {
                        let [dx, dz] = SIDE[side as usize];
                        let q = [x + dx, y, z + dz];
                        let near = |o: &[i32; 4]| o[1] == y && (o[0] - q[0]).abs() + (o[2] - q[2]).abs() < 2;
                        let bed = self.h.beds.iter().any(|b| b[0] == q[0] && b[1] == q[1] && b[2] == q[2]);
                        (ways.contains_key(&q) && self.empty(q[0], q[1], q[2]) && self.inside(q[0], q[2], y / self.s) && !bed && !used.iter().any(near)).then_some([q[0], y, q[2], [1, 0, 3, 2][side as usize]])
                    })
                })
            };
            used.extend(post);
            self.h.posts.push(post.unwrap_or([0, -99, 0, 0]));
        }
    }
    /// Braces and studs on plain walls, plants along the foot of the building.
    fn frame(&mut self) {
        let s = self.span;
        let plain = |v: i32| matches!(what(v), PLASTER | m::LIME_PLASTER);
        for z in s[4]..=s[5] {
            for x in s[0]..=s[1] {
                for (side, d) in SIDE.iter().enumerate() {
                    let (a, b, side) = (x + d[0], z + d[1], side as i32);
                    if self.p.framed {
                        for y in 1..=s[3] {
                            let v = self.get(x, y, z);
                            if v == FREE || v == AIR || !plain(v) || self.f.shape(v) != S_CUBE || self.get(a, y, b) != FREE {
                                continue;
                            }
                            let [tx, tz] = [[0, 1], [0, -1], [-1, 0], [1, 0]][side as usize];
                            let (l, q) = (self.get(x - tx, y, z - tz).max(0), self.get(x + tx, y, z + tz).max(0));
                            let beam = |v: i32| what(v) == what(self.p.post);
                            let glass = l & 255 == GLASS || q & 255 == GLASS;
                            let row = y.rem_euclid(self.s);
                            let o = if y < self.s - 1 {
                                if !glass && x + z & 1 == 0 { prop::STUD } else { 0 }
                            } else if row == 0 {
                                prop::BRACE
                            } else if beam(l) {
                                prop::BRACE_R
                            } else if beam(q) {
                                prop::BRACE_L
                            } else if !glass && x + z & 1 == 0 {
                                prop::STUD
                            } else {
                                0
                            };
                            if o != 0 {
                                self.set(a, y, b, at(o, side, 0));
                            }
                        }
                    }
                    let v = self.get(x, 0, z);
                    if v != FREE && v != AIR && self.f.shape(v) == S_CUBE && self.f.k(v) == K_CUBE && self.inside(x, z, 0) && self.get(a, 0, b) == FREE && self.get(a, -1, b) == FREE && !(side == 3 && a.abs() < 3) {
                        match self.r.index(9) {
                            0 | 1 => {
                                let v = [FERN, FL_RED, FL_WHITE, FL_BLUE, FL_YELLOW][self.r.index(5) as usize];
                                self.set(a, 0, b, v);
                            }
                            2 if self.p.pane != Pane::Arched => {
                                for y in 0..1 + self.r.index(3) {
                                    if self.get(a, y, b) != FREE || !matches!(self.f.k(self.get(x, y, z).max(0)), K_CUBE) || self.get(x, y, z) & 255 == GLASS {
                                        break;
                                    }
                                    self.set(a, y, b, at(prop::IVY, side, 0));
                                }
                            }
                            _ => (),
                        }
                    }
                }
            }
        }
    }
}
