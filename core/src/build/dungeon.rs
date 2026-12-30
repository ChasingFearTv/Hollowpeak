//! Dungeons: rooms behind a keeper, built, dug or grown, or one over the other in a tower, and who lives there. Dungeon.java does the
//! same: change both. Names and stories stay there, from the numbers drawn here.
use super::blueprint::{Blueprint, spin};
use super::dressing;
use super::facts::{Facts, at, sh};
use super::ids::Den as Type;
use super::ids::*;
use super::plan::{About, Gen, NONE, Plan, Vol};
use super::sites::Den;
use crate::chasms::cave;
use crate::exact::{atan2, cos, exp, hypot, sin};
use crate::gen_rng::Rng;
use crate::world::{Col, World};
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Breed {
    Plain,
    Grave,
    Ember,
    Frost,
    Moss,
    Crystal,
    Tide,
    Star,
}
pub const PLAIN: i32 = 0;
pub const SORCERER: i32 = 1;
pub const WARDEN: i32 = 2;
pub const BOSS: i32 = 3;
/// Distance of the rooms from middle to middle.
const PITCH: i32 = 18;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    Entry,
    Hall,
    Guard,
    Heart,
    Store,
    Boss,
    Vault,
}
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub i: i32,
    pub j: i32,
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub hx: i32,
    pub hz: i32,
    pub h: i32,
    pub use_: Use,
    /// Doors on -x +x -z +z.
    pub doors: [i32; 4],
}
impl Room {
    fn new(i: i32, j: i32, use_: Use) -> Room {
        Room { i, j, x: 0, z: 0, y: 0, hx: 0, hz: 0, h: 0, use_, doors: [0; 4] }
    }
}
/// Two rooms by their numbers.
#[derive(Clone, Copy)]
struct Link {
    a: usize,
    b: usize,
    barred: bool,
}
/// Somebody who lives here. id is the bit in the memory of the world.
pub struct Dweller {
    pub at: [f64; 3],
    pub kind: Kind,
    pub breed: Breed,
    pub role: i32,
    pub id: i32,
    pub might: f64,
    /// Stands watch outside.
    pub out: bool,
}
/// Bars that open when everybody in need has fallen, or when there is peace. word: 0 to the keeper, 1 to the vault, 2 to the top.
#[derive(Default)]
pub struct Lock {
    pub bars: Vec<[i32; 4]>,
    pub need: i32,
    pub word: i32,
}

pub struct Dungeon {
    pub site: Arc<Den>,
    /// Who wrote the pages, which keeper, how many years, which relic.
    pub told: [i32; 4],
    /// The heart, the lectern with the old pages, the chest of the vault, the place in front of the entrance.
    pub marks: [Option<[i32; 3]>; 4],
    pub rooms: Vec<Room>,
    pub dwellers: Vec<Dweller>,
    pub locks: Vec<Lock>,
}
impl Dungeon {
    /// In the order in which Dungeon.java reads them.
    pub fn numbers(&self, o: &mut Vec<f64>) {
        o.extend(self.told.map(f64::from));
        for m in self.marks {
            o.push(m.map_or(0., |_| 1.));
            o.extend(m.unwrap_or_default().map(f64::from));
        }
        o.push(self.rooms.len() as f64);
        for q in &self.rooms {
            o.extend([q.i, q.j, q.x, q.z, q.y, q.hx, q.hz, q.h, q.use_ as i32].map(f64::from));
            o.extend(q.doors.map(f64::from));
        }
        o.push(self.dwellers.len() as f64);
        for w in &self.dwellers {
            o.extend(w.at);
            o.extend([w.kind as i32, w.breed as i32, w.role, w.id, w.out as i32].map(f64::from));
            o.push(w.might);
        }
        o.push(self.locks.len() as f64);
        for l in &self.locks {
            o.extend([l.need, l.word, l.bars.len() as i32].map(f64::from));
            o.extend(l.bars.as_flattened().iter().copied().map(f64::from));
        }
    }
}

const DX: [i32; 4] = [-1, 1, 0, 0];
const DZ: [i32; 4] = [0, 0, -1, 1];
fn side(a: Room, b: Room) -> i32 {
    if b.i < a.i {
        0
    } else if b.i > a.i {
        1
    } else if b.j < a.j {
        2
    } else {
        3
    }
}
/// Along wall q: a runs with the stairs, w away from the middle. The third number is the side the steps rise to, as a stair shape.
fn lane(q: i32, a: i32, w: i32) -> [i32; 3] {
    match q & 3 {
        0 => [a, -w, 0],
        1 => [w, a, 2],
        2 => [-a, w, 1],
        _ => [-w, -a, 3],
    }
}
/// The floor of a tower, and its wall.
fn inside(x: i32, z: i32) -> bool {
    x.abs() <= 6 && z.abs() <= 6 && x.abs() + z.abs() <= 10
}
fn edge(x: i32, z: i32) -> bool {
    (-1..=1).any(|b| (-1..=1).any(|a| inside(x + a, z + b)))
}
fn sq(v: f64) -> f64 {
    v * v
}

impl Gen<'_> {
    /// Kinds 4 to 6: the lair behind the trouble of a town, an old place in the open land, one under the ground.
    pub fn dungeon(&mut self, s: Arc<Den>) -> Plan {
        let (x, y, z) = (s.x, s.y, s.z);
        let kind = s.kind;
        let (wild, [wall, floor, trim]) = Type::MADE[kind as usize];
        let mut p = Plan::new([x, y, z], Type::LOOK[kind as usize]);
        p.clear = if s.deep { 0. } else { 17. };
        let r = Rng::of(s.seed.wrapping_mul(31).wrapping_add(7));
        let breed = match kind {
            Type::Crypt => Breed::Grave,
            Type::Forge => Breed::Ember,
            Type::Ice => Breed::Frost,
            Type::Roots => Breed::Moss,
            Type::Crystal => Breed::Crystal,
            Type::Temple => Breed::Tide,
            Type::Tower => Breed::Star,
            _ => Breed::Plain,
        };
        let top = y + 1;
        let f = &self.w.facts;
        let d = Dungeon { site: s.clone(), told: [0; 4], marks: [None; 4], rooms: Vec::new(), dwellers: Vec::new(), locks: Vec::new() };
        let mut b = Draft { g: self, f, p, vol: Vol::new([x, 4, z], [x, 4, z]), site: s, d, kind, wild, wall, floor, trim, top, r, breed, links: Vec::new(), hollow: Vec::new(), reach: HashSet::new() };
        b.make();
        let mut p = b.p;
        p.vol = Some(b.vol);
        p.about = About::Dungeon(b.d);
        p
    }
}

struct Draft<'a, 'g> {
    g: &'a mut Gen<'g>,
    f: &'g Facts,
    p: Plan,
    vol: Vol,
    site: Arc<Den>,
    d: Dungeon,
    kind: Type,
    /// Grown or dug, with round walls, instead of built.
    wild: bool,
    wall: i32,
    floor: i32,
    trim: i32,
    top: i32,
    r: Rng,
    breed: Breed,
    links: Vec<Link>,
    hollow: Vec<f32>,
    /// Where a walker can get to with the bars open.
    reach: HashSet<[i32; 3]>,
}
impl Draft<'_, '_> {
    fn make(&mut self) {
        let s = self.site.clone();
        let mut face = self.r.n(4);
        if let Some(t) = &s.town {
            // the way out looks at the town: 0 -x, 1 +x, 2 -z, 3 +z
            let (dx, dz) = (t.x - s.x, t.z - s.z);
            face = if dx.abs() > dz.abs() { if dx < 0 { 0 } else { 1 } } else if dz < 0 { 2 } else { 3 };
        }
        if s.deep {
            face = self.widest();
        }
        self.d.told = [self.r.n(NAMES), self.r.n(3), 60 + self.r.n(700), self.r.n(8)];
        self.d.marks[3] = Some([s.x + DX[face as usize] * 9, self.top, s.z + DZ[face as usize] * 9]);
        if self.kind == Type::Tower {
            self.vol = Vol::new([s.x - 9, self.top - 4, s.z - 9], [s.x + 9, self.top + 66, s.z + 9]);
            self.tower(face);
        } else {
            self.plan_rooms(face);
            let [mut x0, mut x1, mut z0, mut z1, mut y0] = [s.x - 14, s.x + 14, s.z - 14, s.z + 14, self.top];
            for q in &self.d.rooms {
                x0 = x0.min(q.x - q.hx - 4);
                x1 = x1.max(q.x + q.hx + 4);
                z0 = z0.min(q.z - q.hz - 4);
                z1 = z1.max(q.z + q.hz + 4);
                y0 = y0.min(q.y);
            }
            let over = if self.wild { 13 } else if s.deep { 11 } else { 0 };
            self.vol = Vol::new([x0, y0 - 5, z0], [x1, self.top + over, z1]);
            if self.wild {
                self.dig(face);
            } else {
                self.raise(face);
            }
        }
        for q in self.d.rooms.clone() {
            self.furnish(q);
            if !self.wild {
                self.age(q);
            }
        }
        self.people();
        if self.g.w.style.wilds && !self.wild {
            dressing::dress_rooms(self.g.w, Type::LOOK[self.kind as usize], &mut self.vol, s.x, s.z, self.wall, self.floor);
        }
        let v = &self.vol;
        let far = (s.x - v.x0).max(v.x0 + v.w - s.x).max((s.z - v.z0).max(v.z0 + v.d - s.z)).max(12);
        self.p.grow(s.x - far, s.z - far);
        self.p.grow(s.x + far, s.z + far);
    }

    // short names for what the rooms are made with
    fn set(&mut self, x: i32, y: i32, z: i32, v: i32) {
        self.vol.set(self.f, x, y, z, v);
    }
    fn ix(&self, x: i32, y: i32, z: i32) -> i32 {
        self.vol.at(x, y, z).map_or(-1, |i| i as i32)
    }

    /// The side on which the cave around the way in is widest.
    fn widest(&mut self) -> i32 {
        let (x, y, z) = (self.site.x as f64 + 0.5, self.top as f64 + 1.5, self.site.z as f64 + 0.5);
        let c = *self.g.column(x, z);
        let (mut b, mut best) = (0, 1e9);
        for q in 0..4 {
            let mut v = 0.;
            for k in (4..=14).step_by(3) {
                v += cave(self.g.w, &c, x + (DX[q] * k) as f64, y, z + (DZ[q] * k) as f64).min(4.).max(-4.);
            }
            if v < best {
                (best, b) = (v, q as i32);
            }
        }
        b
    }
    fn ground(&mut self, x: f64, z: f64) -> f64 {
        self.g.column(x + 0.5, z + 0.5).h
    }
    fn room_at(&self, i: i32, j: i32) -> Option<usize> {
        self.d.rooms.iter().position(|q| q.i == i && q.j == j)
    }

    /// Rooms on a grid: one way to the keeper, and branches.
    fn plan_rooms(&mut self, face: i32) {
        let den = self.kind == Type::Den;
        let want = if den { 3 } else { 5 + (self.site.might * 2.4) as i32 + self.r.n(2) } as usize;
        let b = [DX[face as usize], DZ[face as usize]];
        let away = if self.wild { 21 } else { 0 };
        let o = [self.site.x - b[0] * away, self.site.z - b[1] * away];
        // the way is the first rooms, in their order
        let mut y = vec![0; want];
        for _ in 0..60 {
            self.d.rooms.clear();
            let (mut i, mut j) = (0, 0);
            self.d.rooms.push(Room::new(0, 0, Use::Entry));
            while self.d.rooms.len() < want {
                let mut ok = false;
                let mut q = self.r.n(4) as usize;
                for _ in 0..4 {
                    let (p, o) = (i + DX[q], j + DZ[q]);
                    q = (q + 1) & 3;
                    if p.abs() > 3 || o.abs() > 3 || self.room_at(p, o).is_some() || p == b[0] && o == b[1] {
                        continue;
                    }
                    (i, j) = (p, o);
                    ok = true;
                    break;
                }
                if !ok {
                    break;
                }
                let n = self.d.rooms.len();
                self.d.rooms.push(Room::new(i, j, if n == want - 1 { Use::Boss } else if n == want - 2 && !den { Use::Guard } else { Use::Hall }));
            }
            if self.d.rooms.len() < want {
                continue;
            }
            for k in 0..want {
                self.d.rooms[k] = self.size(self.d.rooms[k], o);
            }
            for k in 0..want {
                let lim = self.limit(self.d.rooms[k]);
                let last = if k == 0 { self.top - if self.wild { 9 } else { 12 } } else { y[k - 1] - if den { self.r.n(2) } else { self.r.n(4) } };
                y[k] = lim.min(last).max(16);
            }
            for k in (1..want).rev() {
                y[k - 1] = y[k - 1].min(y[k] + 4);
            }
            if !self.wild || y[0] >= self.top - 13 {
                break;
            }
            // otherwise the way down would be too steep
        }
        let way = self.d.rooms.len();
        for k in 0..way {
            self.d.rooms[k].y = y[k];
            if k > 0 {
                self.join(k - 1, k);
            }
        }
        if !den {
            self.links.last_mut().unwrap().barred = true;
            // side rooms: the vault behind the keeper, the heart, a store, more halls
            if self.beside(way - 1, Use::Vault, o, b) {
                self.links.last_mut().unwrap().barred = true;
            }
        }
        let extra = [Use::Heart, Use::Store, Use::Hall, Use::Hall];
        for e in 0..if den { 1 } else { 2 + self.r.n(3) } {
            for _ in 0..12 {
                let from = if den { 1 } else { self.r.n((way as i32 - 2).max(1)) };
                if self.beside(from as usize, extra[e as usize], o, b) {
                    break;
                }
            }
        }
        if !self.d.rooms.iter().any(|q| q.use_ == Use::Heart) {
            self.d.rooms[1].use_ = Use::Heart;
        }
        for k in 0..self.d.rooms.len() {
            for q in [1, 3] {
                let a = self.d.rooms[k];
                let Some(n) = self.room_at(a.i + DX[q], a.j + DZ[q]) else { continue };
                let b = self.d.rooms[n];
                let last = |u: Use| u as i32 >= 5;
                if last(a.use_) || last(b.use_) || (a.y - b.y).abs() > 3 || a.doors[q] != 0 || self.r.next() > 0.4 {
                    continue;
                }
                self.join(k, n);
            }
        }
    }
    fn size(&mut self, mut q: Room, o: [i32; 2]) -> Room {
        [q.hx, q.hz, q.h] = match q.use_ {
            Use::Entry | Use::Heart => [4, 4, 6],
            Use::Hall => [3 + self.r.n(3), 3 + self.r.n(3), 5 + self.r.n(2)],
            Use::Guard => [5, 5, 6],
            Use::Store | Use::Vault => [3, 3, 5],
            Use::Boss => [6, 6, 9],
        };
        if self.kind == Type::Den {
            (q.hx, q.hz, q.h) = (q.hx.min(5), q.hz.min(5), q.h.min(6));
        }
        q.x = o[0] + q.i * PITCH;
        q.z = o[1] + q.j * PITCH;
        q
    }
    /// The highest floor that keeps the room well under the land above.
    fn limit(&mut self, q: Room) -> i32 {
        let mut m: f64 = 1e9;
        for b in -1..=1 {
            for a in -1..=1 {
                m = m.min(self.ground((q.x + a * (q.hx + 2)) as f64, (q.z + b * (q.hz + 2)) as f64));
            }
        }
        m as i32 - q.h - 5
    }
    fn beside(&mut self, from: usize, u: Use, o: [i32; 2], out: [i32; 2]) -> bool {
        let mut q = self.r.n(4) as usize;
        for _ in 0..4 {
            let a = self.d.rooms[from];
            let (i, j) = (a.i + DX[q], a.j + DZ[q]);
            q = (q + 1) & 3;
            if i.abs() > 3 || j.abs() > 3 || self.room_at(i, j).is_some() || i == out[0] && j == out[1] {
                continue;
            }
            let mut n = self.size(Room::new(i, j, u), o);
            n.y = (a.y - if u == Use::Vault { 1 } else { self.r.n(3) }).max(16);
            let lim = self.limit(n);
            if n.y > lim {
                n.y = lim;
                if a.y - n.y > 4 || n.y < 16 {
                    continue;
                }
            }
            self.d.rooms.push(n);
            self.join(from, self.d.rooms.len() - 1);
            return true;
        }
        false
    }
    fn join(&mut self, a: usize, b: usize) {
        self.links.push(Link { a, b, barred: false });
        let q = side(self.d.rooms[a], self.d.rooms[b]) as usize;
        self.d.rooms[a].doors[q] = 1;
        self.d.rooms[b].doors[q ^ 1] = 1;
    }
    fn ends(&self, l: Link) -> [Room; 2] {
        [self.d.rooms[l.a], self.d.rooms[l.b]]
    }
    fn brick(&mut self) -> i32 {
        let q = self.r.next();
        match self.wall {
            BR_MOSSY if q < 0.35 => COBBLE,
            BR_STONE if q < 0.18 => BR_MOSSY,
            BR_SAND if self.site.foe == Kind::Boneling && q < 0.10 => RUNESTONE,
            BR_SLATE if self.kind != Type::Bunker && q < 0.06 => M_COPPER,
            w => w,
        }
    }

    fn raise(&mut self, face: i32) {
        for l in self.links.clone() {
            self.passage(l, false);
        }
        for q in self.d.rooms.clone() {
            for z in -q.hz - 1..=q.hz + 1 {
                for x in -q.hx - 1..=q.hx + 1 {
                    for y in -1..=q.h {
                        let e = x.abs() > q.hx || z.abs() > q.hz;
                        let mut v = if y == -1 { if x + z & 3 == 0 && x - z & 3 == 0 && self.trim > 89 { self.trim } else { self.floor } } else if e || y == q.h { self.brick() } else { AIR };
                        if e && y == q.h - 1 && !(x.abs() > q.hx && z.abs() > q.hz) {
                            v = if self.trim == LOG_OAK { COBBLE } else { self.trim };
                        }
                        self.set(q.x + x, q.y + y, q.z + z, v);
                    }
                }
            }
        }
        for l in self.links.clone() {
            self.passage(l, true);
        }
        self.well(self.d.rooms[0]);
        if self.site.deep {
            self.cavern(face);
        } else {
            self.entrance(face);
        }
    }

    /// A straight passage with steps in the middle; the doorways are cut when the rooms stand.
    fn passage(&mut self, l: Link, doors: bool) {
        let [a, b] = self.ends(l);
        let q = side(a, b);
        let dx = DX[q as usize];
        let dz = DZ[q as usize];
        let ha = if dx != 0 { a.hx } else { a.hz };
        let hb = if dx != 0 { b.hx } else { b.hz };
        let n = PITCH - ha - hb - 3;
        let drop = (a.y - b.y).abs();
        let from = 1 + (n - drop) / 2;
        let mut lv = a.y;
        let down = b.y < a.y;
        for k in 0..=n + 1 {
            let x = a.x + dx * (ha + 1 + k);
            let z = a.z + dz * (ha + 1 + k);
            let was = lv;
            let mut step: i32 = -1;
            if k >= from && k < from + drop {
                if down {
                    lv -= 1;
                    step = lv;
                } else {
                    step = lv;
                    lv += 1;
                }
            }
            let gap = k == 0 || k == n + 1;
            if gap != doors {
                continue;
            }
            let lo = was.min(lv);
            let hi = was.max(lv) + 4;
            for s in -2..=2_i32 {
                for y in lo - 1..=hi {
                    let e = s.abs() == 2 || y == hi;
                    let xx = x + dz * s;
                    let zz = z + dx * s;
                    if doors {
                        if !e && y >= lo {
                            self.set(xx, y, zz, AIR);
                        }
                        continue;
                    }
                    let v1 = if y == lo - 1 { self.floor } else if e { self.brick() } else if y == step { sh(self.wall, S_STAIR + (if down { q ^ 1 } else { q })) } else { AIR };
                    self.set(xx, y, zz, v1);
                }
            }
            if !doors && k == n / 2 + 1 && step < 0 {
                let s = if self.r.n(2) == 0 { 1 } else { -1 };
                self.set(x + dz * s, lo + 2, z + dx * s, at(prop::WALL_LAMP, if dz != 0 { if s * dz > 0 { 0 } else { 1 } } else if s * dx > 0 { 2 } else { 3 }, 0));
            }
            if !doors && !l.barred && drop < n - 1 && k == 1 && self.r.next() < 0.30 && a.use_ != Use::Entry && self.kind != Type::Fort {
                for s in -1..=1_i32 {
                    if s != (self.site.seed >> 3) % 3 - 1 {
                        self.set(x + dz * s, lo, z + dx * s, at(prop::SPIKES, 3, 0));
                    }
                }
            }
            if doors && l.barred && k == n + 1 {
                let mut o = Lock::default();
                for s in -1..=1_i32 {
                    for y in lo..hi {
                        o.bars.push([x + dz * s, y, z + dx * s, at(prop::BARS, if dx != 0 { 1 } else { 3 }, 0)]);
                    }
                }
                self.lock(l, o);
            }
        }
    }

    /// Winding stairs from the surface down into the first room, two steps wide around an open middle.
    fn well(&mut self, q: Room) {
        for y in q.y + q.h..self.top {
            for z in -4..=4_i32 {
                for x in -4..=4_i32 {
                    let e = x.abs() == 4 || z.abs() == 4;
                    let v1 = if e { if y == self.top - 1 { self.floor } else { self.brick() } } else { AIR };
                    self.set(q.x + x, y, q.z + z, v1);
                }
            }
        }
        let mut y = self.top;
        let turn: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
        self.land(q, -3, -3, y - 1);
        {
            let mut s: i32 = 0;
            while y > q.y {
                let dx = turn[s as usize][0];
                let dz = turn[s as usize][1];
                {
                    let mut k: i32 = -1;
                    while k <= 1 && y > q.y {
                        y -= 1;
                        for w in 2..=3 {
                            let x = dx * k + dz * w;
                            let z = dz * k - dx * w;
                            self.set(q.x + x, y, q.z + z, sh(self.wall, S_STAIR + (if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 })));
                            if y > q.y {
                                self.set(q.x + x, y - 1, q.z + z, self.wall);
                            }
                        }
                        k += 1;
                    }
                }
                if y > q.y {
                    let cx = if dx + dz > 0 { if s == 0 { 2 } else { 2 } } else { -3 };
                    let cz = if s == 0 || s == 3 { -3 } else { 2 };
                    self.land(q, cx, cz, y - 1);
                    if y + 2 > q.y + q.h {
                        self.set(q.x + (if cx < 0 { -3 } else { 3 }), y + 2, q.z + (if cz < 0 { -3 } else { 3 }), at(prop::WALL_LAMP, if cx < 0 { 1 } else { 0 }, 0));
                    }
                }
                s = s + 1 & 3;
            }
        }
        for k in (q.y + 3 + 1..=self.top - 1).rev() {
            self.set(q.x, k, q.z, if k % 6 == 0 { LANTERN } else { at(prop::CHAIN, 3, 0) });
        }
    }

    fn land(&mut self, q: Room, x: i32, z: i32, y: i32) {
        for b in 0..2 {
            for a in 0..2 {
                self.set(q.x + x + a, y, q.z + z + b, self.floor);
            }
        }
    }

    /// The building over the stairs. The origin is the ground in front of the door, the stairs lie at z -6.
    fn entrance(&mut self, face: i32) {
        let mut b = Blueprint::default();
        let w = self.wall;
        let t = self.trim;
        let ruin = self.kind == Type::Fort || self.kind == Type::Temple;
        let tall = if self.kind == Type::Fort { 7 } else if self.kind == Type::Forge { 6 } else if self.kind == Type::Bunker { 4 } else { 5 };
        b.fill([-5, -1, -11], [5, -1, -1], self.floor);
        b.fill([-1, -1, 0], [1, -1, 1], self.floor);
        for z in -11..=-1_i32 {
            for x in -5..=5_i32 {
                for y in 0..tall {
                    let ex = x.abs() == 5;
                    let ez = z == -11 || z == -1;
                    let post = ex && (z + 11) % 5 == 0 || ez && x.abs() % 5 == 0 && x != 0;
                    if !ex && !ez {
                        b.set(x, y, z, AIR);
                        continue;
                    }
                    if z == -1 && x.abs() < 2 && y < 4 {
                        b.set(x, y, z, AIR);
                        continue;
                    }
                    let broken = if ruin { 2.5 + 5. * self.g.w.n.n2(x as f64 * 0.35 + self.site.x as f64, z as f64 * 0.35 + self.site.z as f64).abs() + (if post { 2. } else { 0. }) } else { 99. };
                    if y as f64 > broken {
                        continue;
                    }
                    if self.kind == Type::Temple && !post && y > 0 {
                        continue;
                    }
                    let v = if post { if self.kind == Type::Temple { sh(MARBLE, S_PILLAR) } else { t } } else if y == 2 && !ez && z & 1 == 0 && self.kind != Type::Fort { AIR } else { self.brick() };
                    b.set(x, y, z, v);
                }
            }
        }
        if self.kind == Type::Bunker {
            for x in -6..=6_i32 {
                for z in -12..=0_i32 {
                    let e = x.abs() == 6 || z == -12 || z == 0;
                    b.set(x, 4, z, if e { sh(w, S_SLAB) } else { w });
                    if !e {
                        b.set(x, 5, z, if x.abs() == 5 || z == -11 || z == -1 { sh(w, S_SLAB) } else { GRASS | PLACED });
                    }
                }
            }
        } else if !ruin {
            b.gable(self.f, [-5, 5, -11, -1], tall, if self.kind == Type::Forge { ROOF_RED } else { ROOF_TEAL }, w);
            for x in -4..=4_i32 {
                for z in -10..=-2_i32 {
                    if b.get(x, tall, z) == 0 {
                        b.set(x, tall, z, AIR);
                    }
                }
            }
        } else if self.kind == Type::Temple {
            for x in (-5..=5).step_by(10) {
                for z in -11..=-1_i32 {
                    if self.r.next() < 0.72 {
                        b.set(x, tall, z, MARBLE);
                    }
                }
            }
        }
        b.set(-2, 2, 0, at(prop::WALL_LAMP, 3, 0));
        b.set(2, 2, 0, at(prop::WALL_LAMP, 3, 0));
        b.set(-4, 0, -2, at(if self.kind == Type::Fort { prop::BARREL } else if self.kind == Type::Forge { prop::ANVIL } else { prop::BRAZIER }, 3, 0));
        b.set(4, 0, -2, at(if self.kind == Type::Fort { prop::RACK } else { prop::BRAZIER }, 3, 0));
        b.set(4, 0, -10, at(if self.kind == Type::Crypt { prop::STATUE } else { prop::CRATE }, 3, 0));
        if self.kind == Type::Forge {
            b.fill([-7, -1, -8], [-6, 10, -7], BR_SLATE);
            b.set(-7, 11, -8, at(prop::BRAZIER, 0, 0));
            b.set(-6, 11, -7, at(prop::BRAZIER, 0, 0));
        }
        let turns = if face == 3 { 0 } else if face == 0 { 1 } else if face == 2 { 2 } else { 3 };
        let away = spin(0, -6, turns);
        let (ox, oz) = (self.site.x - away.0, self.site.z - away.1);
        self.g.stamp(&mut self.p, &b, ox, self.top, oz, turns);
        let door = self.d.marks[3].unwrap();
        // what stands around it
        for i in 0..(if self.kind == Type::Crypt { 46 } else { 26 }) {
            let a = self.r.next() * 6.283;
            let d = 10. + self.r.next() * 9.;
            let x = self.site.x + (cos(a) * d) as i32;
            let z = self.site.z + (sin(a) * d) as i32;
            let y = self.g.ground_y(x as f64 + 0.5, z as f64 + 0.5) + 1;
            if (y - self.top).abs() > 2 || (x - door[0]).abs() + (z - door[2]).abs() < 5 {
                continue;
            }
            let s = self.r.n(4);
            match self.kind {
                Type::Crypt => {
                    self.p.add(x, y, z, sh(if self.r.n(3) == 0 { BR_MOSSY } else { COBBLE }, if s & 1 == 0 { S_PANEL_X } else { S_PANEL_Z }), 0);
                    if self.r.n(3) == 0 {
                        self.p.add(x + 1, y, z, if self.r.n(2) == 0 { FL_WHITE } else { at(prop::CANDLES, 3, 0) }, 0);
                    }
                },
                Type::Fort => {
                    if i % 4 == 0 {
                        self.p.add(x, y, z, at(prop::CRATE, s, 0), 0);
                        self.p.add(x + 1, y, z, at(prop::BARREL, s, 0), 0);
                    } else if i % 4 == 1 {
                        {
                            let mut k: i32 = 0;
                            while k < 2 + self.r.n(4) {
                                let v = self.brick();
                                self.p.add(x, y + k, z, v, 0);
                                k += 1;
                            }
                        }
                    } else if i % 4 == 2 {
                        self.p.add(x, y, z, at(prop::HAY, s, 0), 0);
                    } else {
                        self.p.add(x, y, z, sh(LOG_OAK, S_FENCE), 0);
                        self.p.add(x, y + 1, z, sh(LOG_OAK, S_FENCE), 0);
                        self.p.add(x, y + 2, z, at(prop::BONEPILE, s, 0), 0);
                    }
                },
                Type::Temple => {
                    let h = 1 + self.r.n(6);
                    if i < 11 {
                        for k in 0..h {
                            self.p.add(x, y + k, z, sh(MARBLE, S_PILLAR), 0);
                        }
                    } else if i == 12 {
                        self.p.add(x, y, z, at(prop::STATUE, s, 0), 0);
                    }
                },
                _ => {
                    if i % 3 == 0 {
                        self.p.add(x, y, z, at(if i % 2 == 0 { prop::GOODS } else { prop::CRATE }, s, 0), 0);
                    } else if i < 8 {
                        self.p.add(x, y, z, sh(COBBLE, S_SLAB), 0);
                    }
                },
            }
        }
    }

    /// Deep down there is no house over the stairs: a dome cut into the rock, a paved ring with pillars, and lights that somebody left burning.
    fn cavern(&mut self, face: i32) {
        let w = self.g.w;
        let nn = &w.n;
        for z in -11..=11_i32 {
            for x in -11..=11_i32 {
                for y in 0..=10 {
                    let a = x as f64 / 9.2;
                    let b = (y as f64 - 0.5) / 8.2;
                    let k = z as f64 / 9.2;
                    let d = ((a * a + b * b + k * k).sqrt() - 1.) * 8. + 0.7 * nn.n3((self.site.x + x) as f64 * 0.2, y as f64 * 0.2, (self.site.z + z) as f64 * 0.2);
                    let i = self.ix(self.site.x + x, self.top + y, self.site.z + z);
                    if d < 0.8 && i >= 0 && self.vol.v[i as usize] as i32 == NONE {
                        if d < 0. {
                            self.vol.rock(self.site.x + x, self.top + y, self.site.z + z, AIR, d);
                        }
                    }
                }
            }
        }
        for z in -7..=7_i32 {
            for x in -7..=7_i32 {
                let m = x.abs().max(z.abs());
                if m <= 4 || x * x + z * z > 62 {
                    continue;
                }
                for y in 1..=3 {
                    let v1 = if y == 1 { if x + z & 3 == 0 && self.trim > 89 { self.trim } else { self.floor } } else { self.brick() };
                    self.set(self.site.x + x, self.top - y, self.site.z + z, v1);
                }
            }
        }
        for a in (-1..=1).step_by(2) {
            for b in (-1..=1).step_by(2) {
                let x = self.site.x + a * 5;
                let z = self.site.z + b * 5;
                for y in 0..6 {
                    self.set(x, self.top + y, z, if y == 0 || y == 5 { self.trim } else { sh(if self.trim == LOG_OAK { BR_STONE } else { self.trim }, S_PILLAR) });
                }
                self.set(x - a, self.top + 4, z, at(prop::WALL_LAMP, if a > 0 { 0 } else { 1 }, 0));
            }
        }
        let dx = DX[face as usize];
        let dz = DZ[face as usize];
        for s in (-1..=1).step_by(2) {
            self.set(self.site.x + dx * 6 + dz * s * 2, self.top, self.site.z + dz * 6 + dx * s * 2, at(prop::STATUE, face, 0));
            self.set(self.site.x + dx * 6 + dz * s * 3, self.top, self.site.z + dz * 6 + dx * s * 3, at(prop::CANDLES, 3, 0));
        }
        for s in -4..=4_i32 {
            if s.abs() > 1 {
                for q in 0..4 {
                    let w: i32 = 4;
                    if q == face {
                        continue;
                    }
                    self.set(self.site.x + (if DX[q as usize] != 0 { DX[q as usize] * w } else { s }), self.top, self.site.z + (if DZ[q as usize] != 0 { DZ[q as usize] * w } else { s }), sh(self.wall, S_SLAB));
                }
            }
        }
    }

    /// One room over the other; the stairs climb along the walls. The keeper lives on top, close to the sky.
    fn tower(&mut self, face: i32) {
        let n = 5 + (self.site.might * 3.) as i32 + self.r.n(2);
        let high: i32 = 6;
        let mut base = Blueprint::default();
        for z in -8..=8_i32 {
            for x in -8..=8_i32 {
                if inside(x, z) || edge(x, z) {
                    base.set(x, -1, z, self.trim);
                }
            }
        }
        self.g.stamp(&mut self.p, &base, self.site.x, self.top, self.site.z, 0);
        for k in 0..=n {
            let mut q = Room::new(0, k, if k == 0 { Use::Entry } else if k == n - 1 { Use::Boss } else if k == n - 2 { Use::Guard } else if k == 1 { Use::Heart } else if k == n { Use::Vault } else if k == 2 { Use::Store } else { Use::Hall });
            q.x = self.site.x;
            q.z = self.site.z;
            q.y = self.top + k * high;
            q.hz = 6;
            q.hx = q.hz;
            q.h = high - 1;
            self.d.rooms.push(q);
            let roof = k == n;
            for z in -8..=8_i32 {
                for x in -8..=8_i32 {
                    let inside = inside(x, z);
                    let ed = !inside && edge(x, z);
                    if !inside && !ed {
                        if roof && x.abs().max(z.abs()) <= 8 && x.abs() + z.abs() <= 13 {
                            self.set(q.x + x, q.y - 1, q.z + z, self.trim);
                            if x + z & 1 == 0 {
                                self.set(q.x + x, q.y, q.z + z, self.wall);
                            }
                        }
                        continue;
                    }
                    for y in -1..(if roof { 2 } else { high - 1 }) {
                        let corner = x.abs() + z.abs() >= 11;
                        let window = !roof && y >= 1 && y <= 2 && (x == 0 || z == 0) && k > 0;
                        let v = if y == -1 { if inside { if k == 0 { MARBLE } else { self.floor } } else { self.trim } } else if inside { AIR } else if roof { if y == 0 || x + z & 1 == 0 { self.wall } else { AIR } } else if window { sh(GLASS, if x == 0 { S_PANEL_X } else { S_PANEL_Z }) } else if corner && y < high - 2 { self.trim } else if y == high - 2 { self.trim } else { self.wall };
                        self.set(q.x + x, q.y + y, q.z + z, v);
                    }
                }
            }
        }
        for k in 0..n {
            let q = k & 3;
            let y = self.d.rooms[k as usize].y;
            let mut o = (k == n - 2).then(Lock::default);
            // stairs along a wall, then a hole in the ceiling
            for j in 0..high {
                for w in 5..=6 {
                    let mut p = lane(q, j - 3, w);
                    for u in 0..j {
                        self.set(self.site.x + p[0], y + u, self.site.z + p[1], self.trim);
                    }
                    self.set(self.site.x + p[0], y + j, self.site.z + p[1], sh(self.trim, S_STAIR + p[2]));
                    if j >= 2 {
                        self.set(self.site.x + p[0], y + high - 1, self.site.z + p[1], if j == high - 1 { sh(self.trim, S_STAIR + p[2]) } else { AIR });
                    }
                    if let Some(o) = &mut o
                        && j >= 2
                        && j < high - 1
                    {
                        o.bars.push([self.site.x + p[0], y + high - 1, self.site.z + p[1], at(prop::BARS, 3, 0)]);
                    }
                }
            }
            if let Some(mut o) = o {
                for e in &o.bars {
                    self.vol.set(self.f, e[0], e[1], e[2], e[3]);
                }
                (o.need, o.word) = (1, 2);
                self.d.locks.push(o);
            }
            let mut l = lane(q + 2, 2, 6);
            if k > 0 {
                self.set(self.site.x + l[0], y + 2, self.site.z + l[1], at(prop::WALL_LAMP, [3, 0, 2, 1][(q + 2 & 3) as usize], 0));
            }
        }
        for s in -1..=1_i32 {
            for y in 0..4 {
                self.set(self.site.x + (if DX[face as usize] != 0 { DX[face as usize] * 7 } else { s }), self.top + y, self.site.z + (if DZ[face as usize] != 0 { DZ[face as usize] * 7 } else { s }), if y == 3 { self.trim } else { AIR });
            }
        }
        self.set(self.site.x - 2, self.top, self.site.z - 2, at(prop::BRAZIER, 3, 0));
        self.set(self.site.x + 2, self.top, self.site.z + 2, at(prop::BRAZIER, 3, 0));
        self.d.marks[3] = Some([self.site.x + DX[face as usize] * 9, self.top, self.site.z + DZ[face as usize] * 9]);
    }

    fn dig(&mut self, face: i32) {
        self.hollow = vec![9.; self.vol.v.len()];
        let w = self.g.w;
        let nn = &w.n;
        let bx = -DX[face as usize];
        let bz = -DZ[face as usize];
        let mut e = self.d.rooms[0];
        for q in self.d.rooms.clone() {
            let hx = q.hx as f64 + 1.4;
            let hz = q.hz as f64 + 1.4;
            let hy = q.h as f64 * 0.82;
            let cy = q.y as f64 + q.h as f64 * 0.22;
            self.carve(q.x - q.hx - 3, q.y - 3, q.z - q.hz - 3, q.x + q.hx + 3, q.y + q.h + 3, q.z + q.hz + 3, |x, y, z| {
                    let a = (x - q.x as f64 - 0.5) / hx;
                    let b = (y - cy) / hy;
                    let k = (z - q.z as f64 - 0.5) / hz;
                    let l = (a * a + b * b + k * k).sqrt();
                    return ((l - 1.) * hy.min(hx) + 0.8 * nn.n3(x * 0.23, y * 0.23, z * 0.23)).max(q.y as f64 - y);
            });
        }
        for l in self.links.clone() {
            let [a, b] = self.ends(l);
            self.tunnel(a.x as f64 + 0.5, a.y as f64, a.z as f64 + 0.5, b.x as f64 + 0.5, b.y as f64, b.z as f64 + 0.5, ((if side(a, b) < 2 { a.hx } else { a.hz }) - 1) as f64, ((if side(a, b) < 2 { b.hx } else { b.hz }) - 1) as f64);
        }
        self.tunnel(self.site.x as f64 + 0.5 - (bx * 11) as f64, self.top as f64, self.site.z as f64 + 0.5 - (bz * 11) as f64, e.x as f64 + 0.5, e.y as f64, e.z as f64 + 0.5, 6., 3.);
        let deep = self.site.deep;
        let qx = self.site.x as f64 + 0.5 - (bx * 8) as f64;
        let qz = self.site.z as f64 + 0.5 - (bz * 8) as f64;
        let mut here = Col::DRY;
        if deep {
            let top = self.top as f64;
            self.carve(qx as i32 - 9, self.top - 3, qz as i32 - 9, qx as i32 + 9, self.top + 9, qz as i32 + 9, |x, y, z| {
                    let a = (x - qx) / 6.4;
                    let b = (y - top - 0.6) / 5.2;
                    let k = (z - qz) / 6.4;
                    return (((a * a + b * b + k * k).sqrt() - 1.) * 5.4 + 0.9 * nn.n3(x * 0.2, y * 0.2, z * 0.2)).max(top - y);
            });
        }
        // a knoll over the way in
        let mx = self.site.x as f64 + 0.5 + bx as f64 * 2.5;
        let mz = self.site.z as f64 + 0.5 + bz as f64 * 2.5;
        let rock = if self.kind == Type::Roots { ANCIENTWOOD } else if self.kind == Type::Ice { ICE } else if self.kind == Type::Crystal { SLATE } else { STONE };
        for z in self.vol.z0..self.vol.z0 + self.vol.d {
            for x in self.vol.x0..self.vol.x0 + self.vol.w {
                let gy = self.ground(x as f64, z as f64);
                let dq = if deep { hypot(x as f64 + 0.5 - qx, z as f64 + 0.5 - qz) } else { 99. };
                if dq < 13. {
                    here = *self.g.column(x as f64 + 0.5, z as f64 + 0.5);
                }
                let da = hypot(x as f64 + 0.5 - mx, z as f64 + 0.5 - mz);
                let ang = atan2(z as f64 + 0.5 - mz, x as f64 + 0.5 - mx);
                let rr = if self.kind == Type::Roots { 5.4 + 1.5 * cos(ang * 6.) } else { 7.6 };
                let near = da < 13. && !deep;
                for y in self.vol.y0..self.vol.y0 + self.vol.h {
                    let i = self.ix(x, y, z);
                    let h = self.hollow[i as usize] as f64;
                    let land = gy - (y as f64 + 0.5);
                    let mut knoll: f64 = -9.;
                    if near {
                        let u = y as f64 + 0.5 - self.top as f64 + 2.;
                        knoll = if self.kind == Type::Roots { (rr + exp(-(0.0_f64).max(u - 1.) * 0.5) * 2.2 - u * 0.22 - da).min(9.4 - u) } else { (1. - (da * da / (rr * rr) + u * u / 60.).sqrt()) * 5. + 0.9 * nn.n3(x as f64 * 0.21, y as f64 * 0.21, z as f64 * 0.21) };
                    }
                    let mut solid = land.max(knoll);
                    if dq < 13. && h < 1.9 && h > 0. && y >= self.top {
                        let cd = cave(w, &here, x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
                        if cd <= 0. {
                            self.vol.rock(x, y, z, AIR, (-1.0_f64).max(cd));
                            continue;
                        }
                        solid = solid.min(cd);
                    }
                    if h < 1.9 && (solid > -0.2 || h < 0.) {
                        let mut d = solid.min(h);
                        if h >= 1. && knoll <= land && land > 1. {
                            d = 1.;
                        }
                        if d <= 0. && land < -1. && knoll < -1. {
                            continue;
                        }
                        let v1 = if knoll > land { rock } else if h > 0.2 && ((y + 1) as f64) <= self.floor_at(x, z, y) { self.floor } else { self.wall };
                        self.vol.rock(x, y, z, v1, d);
                    } else if knoll > -1. && knoll > land - 0.5 && y as f64 > gy - 3. {
                        self.vol.rock(x, y, z, rock, solid);
                    }
                }
            }
        }
        for l in self.links.clone() {
            if l.barred {
                self.bars(l);
            }
        }
        if self.kind == Type::Mine {
            for l in self.links.clone() {
                if !l.barred {
                    self.frame(l);
                }
            }
        }
        self.mouth(bx, bz);
    }

    fn carve(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, f: impl Fn(f64, f64, f64) -> f64) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                for y in y0..=y1 {
                    let i = self.ix(x, y, z);
                    if i >= 0 {
                        self.hollow[i as usize] = (self.hollow[i as usize] as f64).min(f(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5)) as f32;
                    }
                }
            }
        }
    }

    /// A round passage with a flat floor; it stays level for la and lb metres at its ends and slopes between them.
    fn tunnel(&mut self, ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64, la: f64, lb: f64) {
        let l = hypot(bx - ax, bz - az);
        let ux = (bx - ax) / l;
        let uz = (bz - az) / l;
        let w = self.g.w;
        let nn = &w.n;
        self.carve(ax.min(bx) as i32 - 5, ay.min(by) as i32 - 4, az.min(bz) as i32 - 5, ax.max(bx) as i32 + 5, ay.max(by) as i32 + 7, az.max(bz) as i32 + 5, |x, y, z| {
                let t = (x - ax) * ux + (z - az) * uz;
                let mut p = ((x - ax) * uz - (z - az) * ux).abs();
                let k = (0.0_f64).max((1.0_f64).min((t - la) / (1.0_f64).max(l - la - lb)));
                let fl = ay + (by - ay) * k;
                let over = (0.0_f64).max((-t).max(t - l));
                p = hypot(p, over);
                return ((hypot(p / 2.0, (y - fl - 1.35) / 2.25) - 1.) * 2. + 0.45 * nn.n3(x * 0.3, y * 0.3, z * 0.3)).max(fl - y);
        });
    }

    /// Is this the rock right under a floor?
    fn floor_at(&self, x: i32, z: i32, y: i32) -> f64 {
        let i = self.ix(x, y + 1, z);
        let k = self.ix(x, y + 2, z);
        if i >= 0 && self.hollow[i as usize] < 0. || k >= 0 && self.hollow[k as usize] < 0. { (y + 1) as f64 } else { -1. }
    }

    /// Pit props: two posts and a beam.
    fn frame(&mut self, l: Link) {
        let [a, b] = self.ends(l);
        let q = side(a, b);
        let dx = DX[q as usize];
        let dz = DZ[q as usize];
        let ha = if dx != 0 { a.hx } else { a.hz };
        let hb = if dx != 0 { b.hx } else { b.hz };
        for k in (ha + 2..PITCH - hb - 1).step_by(3) {
            let x = a.x + dx * k;
            let z = a.z + dz * k;
            let fy = self.floor(x, z, a.y.max(b.y) + 2);
            if fy < 0 {
                continue;
            }
            for s in -2..=2_i32 {
                for y in 0..=3 {
                    if s.abs() == 2 || y == 3 {
                        self.set(x + dz * s, fy + y, z + dx * s, if y == 3 { LOG_PINE } else { sh(LOG_PINE, S_PILLAR) });
                    }
                }
            }
            self.set(x, fy + 2, z, if k % 2 == 0 { LANTERN } else { AIR });
        }
    }

    /// The first free cell over the floor, searching down from y; -1 when there is none.
    fn floor(&self, x: i32, z: i32, mut y: i32) -> i32 {
        {
            let mut k: i32 = 0;
            while k < 14 {
                if self.open(x, y, z) && !self.open(x, y - 1, z) {
                    return y;
                }
                k += 1;
                y -= 1;
            }
        }
        -1
    }

    fn open(&self, x: i32, y: i32, z: i32) -> bool {
        let i = self.ix(x, y, z);
        i >= 0 && self.vol.v[i as usize] as i32 == AIR && (self.vol.r[i as usize] as i32 == 0 || (self.vol.r[i as usize] as i32) < -20)
    }

    /// Adds a spike or a root: a tapering rod of round material.
    fn grow(&mut self, x: f64, y: f64, z: f64, mut dx: f64, mut dy: f64, mut dz: f64, len: f64, r0: f64, r1: f64, id: i32) {
        let l = (dx * dx + dy * dy + dz * dz).sqrt();
        dx /= l;
        dy /= l;
        dz /= l;
        let e = r0.max(r1) + 1.2;
        let ex = x + dx * len;
        let ey = y + dy * len;
        let ez = z + dz * len;
        {
            let mut k = (z.min(ez) - e) as i32;
            while (k as f64) <= z.max(ez) + e {
                {
                    let mut i = (x.min(ex) - e) as i32;
                    while (i as f64) <= x.max(ex) + e {
                        {
                            let mut j = (y.min(ey) - e) as i32;
                            while (j as f64) <= y.max(ey) + e {
                                'next1: {
                                    let px = i as f64 + 0.5 - x;
                                    let py = j as f64 + 0.5 - y;
                                    let pz = k as f64 + 0.5 - z;
                                    let t = (0.0_f64).max(len.min(px * dx + py * dy + pz * dz));
                                    let d = r0 + (r1 - r0) * t / len - (sq(px - dx * t) + sq(py - dy * t) + sq(pz - dz * t)).sqrt();
                                    if d <= -0.9 {
                                        break 'next1;
                                    }
                                    let q = self.ix(i, j, k);
                                    if q < 0 {
                                        break 'next1;
                                    }
                                    let none = self.vol.v[q as usize] as i32 == NONE;
                                    if if none { d <= 0. || (j as f64) < (if self.site.deep { self.top as f64 } else { self.ground(i as f64, k as f64) }) - 1. } else { self.vol.r[q as usize] as i32 == 0 || d * 127. <= self.vol.r[q as usize] as f64 || self.vol.v[q as usize] as i32 != AIR && !self.f.smooth(self.vol.v[q as usize] as i32) } {
                                        break 'next1;
                                    }
                                    self.vol.rock(i, j, k, if d > 0. { id } else { AIR }, d);
                                }
                                j += 1;
                            }
                        }
                        i += 1;
                    }
                }
                k += 1;
            }
        }
    }

    /// A cluster of eggs on the floor.
    fn eggs(&mut self, x: f64, y: f64, z: f64, n: i32) {
        for k in 0..n {
            let a = self.r.next() * 6.283;
            let d = k as f64 * 0.5;
            let fx = (x + cos(a) * d).floor() as i32;
            let fz = (z + sin(a) * d).floor() as i32;
            let fy = self.floor(fx, fz, y as i32 + 2);
            if fy < 0 {
                continue;
            }
            let v1 = 0.5 + self.r.next() * 0.3;
            self.grow(fx as f64 + 0.5, fy as f64 + 0.1, fz as f64 + 0.5, 0., 1., 0., v1, 0.62, 0.46, STEMFLESH);
        }
    }

    /// Signs of what waits inside.
    fn mouth(&mut self, bx: i32, bz: i32) {
        let fx = self.site.x - bx * 6;
        let fz = self.site.z - bz * 6;
        match self.kind {
            Type::Mine => {
                for k in 0..2 {
                    for s in -3..=3_i32 {
                        for y in 0..=4 {
                            if s.abs() == 3 || y == 4 {
                                self.set(fx + bx * k * 3 + bz * s, self.top + y, fz + bz * k * 3 + bx * s, if y == 4 { LOG_PINE } else { sh(LOG_PINE, S_PILLAR) });
                            }
                        }
                    }
                }
                self.set(fx, self.top + 3, fz, LANTERN);
                self.set(fx - bx * 2 + bz * 5, self.top, fz - bz * 2 + bx * 5, at(prop::LOGPILE, 3, 0));
                self.set(fx - bx * 2 - bz * 5, self.top, fz - bz * 2 - bx * 5, at(prop::BARREL, 3, 0));
            },
            Type::Crystal => {
                for k in 0..7 {
                    let a = k as f64 * 0.9 + self.r.next() * 0.5;
                    let d = 5.5 + self.r.next() * 2.5;
                    let x = self.site.x as f64 + bx as f64 * 2.5 + cos(a) * d;
                    let z = self.site.z as f64 + bz as f64 * 2.5 + sin(a) * d;
                    if (x - self.site.x as f64) * -bx as f64 + (z - self.site.z as f64) * -bz as f64 > 3. {
                        continue;
                    }
                    let v1 = 3. + self.r.next() * 5.;
                    let v2 = if self.r.n(3) == 0 { CRYSTAL_PINK } else { CRYSTAL_CYAN };
                    self.grow(x, (self.top - 1) as f64, z, cos(a) * 0.35, 1., sin(a) * 0.35, v1, 0.9, 0.15, v2);
                }
            },
            Type::Ice => {
                for k in 0..8 {
                    let a = k as f64 * 0.8;
                    let d: f64 = 6.6;
                    let x = self.site.x as f64 + bx as f64 * 2.5 + cos(a) * d;
                    let z = self.site.z as f64 + bz as f64 * 2.5 + sin(a) * d;
                    if (x - self.site.x as f64) * -bx as f64 + (z - self.site.z as f64) * -bz as f64 > 3. {
                        continue;
                    }
                    let v3 = 4. + self.r.next() * 5.;
                    self.grow(x, (self.top - 1) as f64, z, cos(a) * 0.15, 1., sin(a) * 0.15, v3, 1., 0.1, ICE);
                }
            },
            Type::Hive => {
                // a lip of wax around the way in, with drips and the first eggs
                for k in 0..11 {
                    let a = k as f64 * 0.571;
                    let d = 4.6 + self.r.next() * 1.2;
                    let x = self.site.x as f64 + 0.5 + bx as f64 * 1.5 + cos(a) * d;
                    let z = self.site.z as f64 + 0.5 + bz as f64 * 1.5 + sin(a) * d;
                    if (x - self.site.x as f64) * -bx as f64 + (z - self.site.z as f64) * -bz as f64 > 3.4 {
                        continue;
                    }
                    let v4 = 3.4 + self.r.next() * 4.;
                    self.grow(x, (self.top - 1) as f64, z, -cos(a) * 0.22, 1., -sin(a) * 0.22, v4, 1.15, 0.35, COMB);
                }
                for k in 0..6 {
                    let a = self.r.next() * 6.283;
                    let d = 5. + self.r.next() * 3.;
                    self.eggs(fx as f64 + cos(a) * d, self.top as f64, fz as f64 + sin(a) * d, 2);
                }
            },
            Type::Roots => {
                for k in 0..7 {
                    let a = k as f64 * 0.9 + 0.3;
                    let x = self.site.x as f64 + bx as f64 * 2.5 + cos(a) * 5.;
                    let z = self.site.z as f64 + bz as f64 * 2.5 + sin(a) * 5.;
                    if (x - self.site.x as f64) * -bx as f64 + (z - self.site.z as f64) * -bz as f64 > 3. {
                        continue;
                    }
                    self.grow(x, self.top as f64 + 2.4, z, cos(a), -0.42, sin(a), 7., 1.1, 0.3, ANCIENTWOOD);
                }
                self.set(fx + bz * 3, self.top, fz + bx * 3, GLOWCAP);
                self.set(fx - bz * 3, self.top, fz - bx * 3, GLOWCAP);
            },
            _ => {
                for k in 0..5 {
                    let x = fx - bx * self.r.n(4) + bz * (self.r.n(9) - 4);
                    let z = fz - bz * self.r.n(4) + bx * (self.r.n(9) - 4);
                    let y = if self.site.deep { self.floor(x, z, self.top + 2) } else { self.g.ground_y(x as f64 + 0.5, z as f64 + 0.5) + 1 };
                    if y > 0 && self.ix(x, y, z) >= 0 {
                        let v = at(prop::BONEPILE, self.r.n(4), 0);
                        self.set(x, y, z, v);
                    }
                }
            },
        }
    }

    /// A free place for a thing on the floor along a wall, away from the doors, or null.
    fn wallside(&mut self, q: Room) -> Option<[i32; 4]> {
        for tr in 0..30 {
            let s = self.r.n(4);
            let len = if s < 2 { q.hz } else { q.hx };
            let o = self.r.n(len * 2 + 1) - len;
            if o.abs() < 2 {
                continue;
            }
            let off = if self.wild { self.r.n(2) } else { 0 };
            let x = q.x + (if s == 0 { -q.hx + off } else if s == 1 { q.hx - off } else { o });
            let z = q.z + (if s == 2 { -q.hz + off } else if s == 3 { q.hz - off } else { o });
            let y = if self.wild { self.floor(x, z, q.y + 2) } else { q.y };
            if y < 0 || (y - q.y).abs() > 1 || !self.open(x, y, z) || self.open(x, y - 1, z) {
                continue;
            }
            if self.kind == Type::Tower && (!inside(x - self.site.x, z - self.site.z) || !self.open(x, y + 1, z) || self.vol.get(x, y - 1, z) == at(prop::BARS, 3, 0)) {
                continue;
            }
            return Some([x, y, z, s ^ 1]);
        }
        None
    }

    fn put(&mut self, q: Room, id: i32, n: i32) {
        for i in 0..n {
            let Some(p) = self.wallside(q) else { continue };
            let a = self.old(id, p);
            if a != id {
                self.set(p[0], p[1], p[2], at(a, p[3], 0));
                self.r.n(16);
            } else {
                let v = if self.f.prop(id) { at(id, p[3], self.r.n(16)) } else { id };
                self.set(p[0], p[1], p[2], v);
            }
        }
    }

    fn free(&mut self, x: i32, y: i32, z: i32, v: i32) {
        if self.open(x, y, z) && !self.open(x, y - 1, z) {
            self.set(x, y, z, v);
        }
    }

    fn chest(&mut self, q: Room, dx: i32, dz: i32) -> Option<[i32; 3]> {
        for o in [[dx, dz], [0, 0], [1, 1], [-1, 1], [1, -1], [-1, -1], [2, 0], [0, 2]] {
            let x = q.x + o[0];
            let z = q.z + o[1];
            let y = if self.wild { self.floor(x, z, q.y + 2) } else { q.y };
            if y >= 0 && self.open(x, y, z) && !self.open(x, y - 1, z) {
                self.set(x, y, z, CHEST);
                return Some([x, y, z]);
            }
        }
        None
    }

    fn furnish(&mut self, q: Room) {
        let k = self.r.n(3);
        let big = q.hx.min(q.hz);
        let wild = self.wild;
        if !wild && big >= 5 && self.kind != Type::Tower {
            for b in (-1..=1).step_by(2) {
                for a in (-1..=1).step_by(2) {
                    let x = q.x + a * (q.hx - 2);
                    let z = q.z + b * (q.hz - 2);
                    for y in 0..q.h {
                        self.set(x, q.y + y, z, if y == 0 || y == q.h - 1 { self.trim } else { sh(if self.trim == LOG_OAK { BR_STONE } else { self.trim }, S_PILLAR) });
                    }
                }
            }
        }
        if !wild && self.kind != Type::Tower && q.use_ != Use::Entry {
            for s in 0..4 {
                if q.doors[s as usize] == 0 || q.use_ == Use::Boss {
                    let o = if q.use_ == Use::Boss { 3 } else { 0 };
                    let x = q.x + (if s < 2 { DX[s as usize] * q.hx } else { o });
                    let z = q.z + (if s < 2 { o } else { DZ[s as usize] * q.hz });
                    self.set(x, q.y + 2, z, at(prop::WALL_LAMP, s ^ 1, 0));
                    if q.use_ != Use::Boss && self.r.next() < 0.5 {
                        break;
                    }
                }
            }
        }
        if wild {
            for i in 0..(if q.use_ == Use::Boss { 8 } else { 4 }) + (if self.kind == Type::Crystal { 4 } else { 0 }) {
                self.grown(q, i);
            }
        }
        match q.use_ {
            Use::Heart => {
                self.heart(q);
                return;
            },
            Use::Vault => {
                self.d.marks[2] = self.chest(q, 0, 0);
                self.put(q, if self.kind == Type::Fort { prop::CRATE } else { prop::VASES }, 2);
                self.put(q, M_GOLD, 1 + (self.site.might * 2.) as i32);
                return;
            },
            Use::Store => {
                self.chest(q, 0, 0);
                self.put(q, prop::CRATE, 2);
                self.put(q, prop::BARREL, 2);
                self.put(q, prop::WEB, 1);
                return;
            },
            Use::Entry => {
                self.put(q, if self.kind == Type::Crypt { prop::BONEPILE } else { prop::VASES }, if wild { 0 } else { 2 });
                if self.kind == Type::Temple {
                    for z in -1..=1_i32 {
                        for x in -1..=1_i32 {
                            self.set(q.x + x, q.y - 1, q.z + z, WATER);
                            self.set(q.x + x, q.y - 2, q.z + z, self.floor);
                        }
                    }
                }
                return;
            },
            _ => {
            },
        }
        if q.use_ == Use::Boss {
            if self.kind != Type::Tower && self.kind != Type::Den && !wild {
                self.free(q.x, q.y, q.z, at(if self.kind == Type::Forge { prop::ANVIL } else { prop::THRONE }, 3, 0));
            }
            if self.kind == Type::Tower {
                self.free(q.x + 2, q.y, q.z + 2, at(prop::TELESCOPE, 0, 0));
            }
            if self.kind == Type::Crypt || self.kind == Type::Temple {
                self.free(q.x - 3, q.y, q.z, at(home::BONE_ALTAR, 3, 0));
            }
            self.put(q, prop::BRAZIER, if wild && self.kind != Type::Mine { 0 } else { 2 });
            if self.kind == Type::Roots || self.kind == Type::Den {
                self.put(q, GLOWCAP, 6);
            }
            self.put(q, prop::BONEPILE, 2);
            if self.vaultless() {
                self.d.marks[2] = self.chest(q, 0, 3);
            }
            return;
        }
        match self.kind {
            Type::Crypt => {
                if k == 0 {
                    for s in (-1..=1).step_by(2) {
                        for o in (-q.hz + 1..q.hz).step_by(3) {
                            self.free(q.x + s * (q.hx - 1), q.y, q.z + o, at(prop::COFFIN, 3, 0));
                        }
                    }
                } else if k == 1 {
                    self.put(q, prop::BONEPILE, 4);
                    self.put(q, prop::WEB, 2);
                } else {
                    let v1 = at(prop::STATUE, self.r.n(4), 0);
                    self.free(q.x, q.y, q.z, v1);
                    self.put(q, prop::CANDLES, 3);
                }
            },
            Type::Fort => {
                if k == 0 {
                    self.put(q, prop::RACK, 2);
                    self.put(q, prop::DUMMY, 1);
                    self.put(q, prop::CRATE, 2);
                } else if k == 1 {
                    self.free(q.x, q.y, q.z, at(prop::TABLE, 0, 0));
                    self.put(q, prop::CHAIR, 2);
                    self.put(q, prop::CAULDRON, 1);
                    self.put(q, prop::SACKS, 2);
                } else {
                    self.put(q, prop::HAY, 5);
                }
                self.put(q, prop::BARREL, 1);
            },
            Type::Hive => {
                self.ore(q, 9);
                self.put(q, if k == 0 { prop::WEB } else if k == 1 { prop::BONEPILE } else { GLOWCAP }, 2);
            },
            Type::Mine => {
                self.put(q, prop::LOGPILE, 1);
                self.put(q, prop::CRATE, 2);
                self.put(q, if k == 0 { prop::BARREL } else if k == 1 { prop::GRINDSTONE } else { prop::SACKS }, 2);
                self.ore(q, 26);
            },
            Type::Temple => {
                if k == 0 && big > 2 {
                    for z in -big + 2..=big - 2 {
                        for x in -big + 2..=big - 2 {
                            if x.abs() == big - 2 && z.abs() == big - 2 && big > 3 {
                                continue;
                            }
                            self.set(q.x + x, q.y - 1, q.z + z, WATER);
                            self.set(q.x + x, q.y - 2, q.z + z, self.floor);
                        }
                    }
                } else if k == 1 {
                    self.put(q, SHELF, 4);
                    self.put(q, prop::LECTERN, 1);
                } else {
                    let v2 = at(prop::STATUE, self.r.n(4), 0);
                    self.free(q.x, q.y, q.z, v2);
                    self.put(q, prop::VASES, 3);
                }
            },
            Type::Forge => {
                if k == 0 {
                    for s in (-1..=1).step_by(2) {
                        for o in -q.hz + 1..q.hz {
                            if o.abs() < 2 {
                                continue;
                            }
                            self.set(q.x + s * (q.hx - 1), q.y - 1, q.z + o, LAVA);
                            self.set(q.x + s * (q.hx - 1), q.y - 2, q.z + o, self.wall);
                        }
                    }
                } else if k == 1 {
                    self.put(q, FURNACE, 2);
                    self.put(q, prop::ANVIL, 1);
                    self.put(q, prop::LOGPILE, 1);
                } else {
                    self.put(q, prop::RACK, 2);
                    self.put(q, prop::GOODS, 1);
                    self.put(q, prop::GRINDSTONE, 1);
                }
            },
            Type::Tower => {
                if k == 0 {
                    self.put(q, SHELF, 4);
                    self.put(q, prop::LECTERN, 1);
                } else if k == 1 {
                    self.put(q, prop::MAPTABLE, 1);
                    self.put(q, prop::CHAIR, 1);
                    self.put(q, prop::VASES, 2);
                } else {
                    self.put(q, prop::BOTTLES, 2);
                    self.put(q, prop::CAULDRON, 1);
                    self.put(q, prop::CRATE, 1);
                }
                self.put(q, prop::CANDLES, 1);
            },
            Type::Bunker => {
                if k == 0 {
                    for s in (-1..=1).step_by(2) {
                        for o in (-q.hz + 1..q.hz).step_by(2) {
                            if o.abs() > 1 {
                                self.free(q.x + s * (q.hx - 1), q.y, q.z + o, at(prop::HAY, 3, 0));
                            }
                        }
                    }
                    self.put(q, prop::CRATE, 1);
                } else if k == 1 {
                    self.put(q, BENCH, 1);
                    self.put(q, FURNACE, 1);
                    self.put(q, prop::RACK, 1);
                    self.put(q, prop::ANVIL, 1);
                    self.put(q, prop::BARREL, 1);
                } else {
                    self.free(q.x, q.y, q.z, at(prop::TABLE, 0, 0));
                    self.put(q, prop::CHAIR, 2);
                    self.put(q, SHELF, 3);
                    self.put(q, prop::MAPTABLE, 1);
                    self.put(q, prop::SACKS, 2);
                }
            },
            Type::Ice => {
                self.put(q, prop::STATUE, k);
                self.put(q, prop::COFFIN, if k == 0 { 2 } else { 0 });
            },
            Type::Roots => {
                self.put(q, prop::WEB, 2);
                self.put(q, GLOWCAP, 5);
                self.put(q, MOONBLOOM, 1);
            },
            Type::Crystal => { self.ore(q, 16); },
            _ => {
                self.put(q, prop::BONEPILE, 3);
                self.put(q, prop::HAY, 2);
            },
        }
        if self.r.next() < 0.30 + self.site.might * 0.2 && self.kind != Type::Den {
            if let Some(p) = self.wallside(q) {
                self.set(p[0], p[1], p[2], CHEST);
            }
        }
    }

    /// What time leaves in a built room: webs in the corners, faded banners, chains, fallen stones.
    fn age(&mut self, q: Room) {
        let tower = self.kind == Type::Tower;
        let dye = self.r.n(16);
        let up = q.y + q.h - 1 - (if tower { 1 } else { 0 });
        for b in (-1..=1).step_by(2) {
            for a in (-1..=1).step_by(2) {
                if !tower && self.r.next() < 0.45 {
                    self.air(q.x + a * q.hx, up, q.z + b * q.hz, at(prop::WEB, if a < 0 { 1 } else { 0 }, 0));
                }
            }
        }
        for s in 0..4 {
            let len = if s < 2 { q.hz } else { q.hx };
            for o in (-len + 1..len).step_by(2) {
                if o.abs() < 2 || self.r.next() > 0.30 {
                    continue;
                }
                let x = q.x + (if s < 2 { DX[s as usize] * q.hx } else { o });
                let z = q.z + (if s < 2 { o } else { DZ[s as usize] * q.hz });
                let y = q.y + (q.h - 2).min(3);
                if self.vol.get(x + DX[s as usize], y, z + DZ[s as usize]) == NONE || !self.solid(x + DX[s as usize], y, z + DZ[s as usize]) {
                    continue;
                }
                self.air(x, y, z, at(if self.kind == Type::Forge { prop::CHAIN } else { prop::BANNER }, s ^ 1, if self.site.foe == Kind::Gruk { 14 } else { dye }));
            }
        }
        if q.use_ != Use::Entry && !tower {
            for i in 0..2 + q.hx {
                let x = q.x + self.r.n(q.hx * 2 + 1) - q.hx;
                let z = q.z + self.r.n(q.hz * 2 + 1) - q.hz;
                if (x - q.x).abs().min((z - q.z).abs()) < 2 && self.r.n(3) > 0 {
                    continue;
                }
                if i % 3 == 0 {
                    {
                        let mut k: i32 = 0;
                        while k < 1 + self.r.n(3) {
                            if q.h > 5 && (x - q.x).abs() + (z - q.z).abs() > 1 {
                                let v1 = at(prop::CHAIN, self.r.n(4), 0);
                                self.air(x, q.y + q.h - 1 - k, z, v1);
                            }
                            k += 1;
                        }
                    }
                } else if self.r.n(2) == 0 {
                    let v2 = sh(if self.r.n(2) == 0 { COBBLE } else { self.wall }, S_SLAB);
                    self.free(x, q.y, z, v2);
                } else {
                    let v3 = if self.kind == Type::Temple || self.kind == Type::Crypt { if self.r.n(3) == 0 { FERN } else { at(prop::BONEPILE, self.r.n(4), 0) } } else { at(prop::BONEPILE, self.r.n(4), 0) };
                    self.free(x, q.y, z, v3);
                }
            }
        }
    }

    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        let v = self.vol.get(x, y, z);
        v != NONE && self.f.solid(v & 255) && !self.f.prop(v & 255)
    }

    fn air(&mut self, x: i32, y: i32, z: i32, v: i32) {
        if self.vol.get(x, y, z) == AIR {
            self.set(x, y, z, v);
        }
    }

    fn vaultless(&self) -> bool {
        for q in self.d.rooms.clone() {
            if q.use_ == Use::Vault {
                return false;
            }
        }
        true
    }

    /// Something of the place itself reaches into the room, and lights it.
    fn grown(&mut self, q: Room, n: i32) {
        let w = if q.hx > 4 { 0.33 } else { 0.19 };
        let a = self.r.n(4) as f64 * 1.5708 + 0.7854 + (self.r.next() * 2. - 1.) * w;
        let x = q.x as f64 + 0.5 + cos(a) * (q.hx as f64 + 0.1);
        let z = q.z as f64 + 0.5 + sin(a) * (q.hz as f64 + 0.1);
        // between the doors
        let ix = (q.x as f64 + 0.5 - x) * 0.10;
        let iz = (q.z as f64 + 0.5 - z) * 0.10;
        match self.kind {
            Type::Crystal => {
                let id = if self.r.n(3) == 0 { CRYSTAL_PINK } else { CRYSTAL_CYAN };
                let tall = (if n % 3 == 0 { 3.4 } else { 1.6 }) + self.r.next() * 1.6;
                if n % 4 == 3 {
                    self.grow(x, q.y as f64 + q.h as f64 * 0.9, z, ix, -1., iz, tall, 0.8, 0.12, id);
                } else {
                    self.grow(x, q.y as f64 - 0.8, z, ix, 1., iz, tall, 0.85, 0.12, id);
                    self.grow(x, q.y as f64 - 0.8, z, ix * 4. + 0.3, 1., iz * 4. - 0.3, tall * 0.55, 0.55, 0.1, id);
                }
            },
            Type::Ice => {
                if n % 3 == 0 {
                    self.grow(x, (q.y - 1) as f64, z, 0., 1., 0., (q.h + 3) as f64, 1., 0.8, ICE);
                } else {
                    let v1 = 1.6 + self.r.next() * 1.7;
                    self.grow(x, q.y as f64 - 0.8, z, ix, 1., iz, v1, 0.62, 0.1, CRYSTAL_CYAN);
                }
            },
            Type::Roots => {
                self.grow(x, (q.y + q.h) as f64, z, ix, -1.3, iz, q.h as f64 + 1.5, 0.75, 0.35, ANCIENTWOOD);
                let fy = self.floor(x as i32, z as i32, q.y + 2);
                if fy > 0 {
                    self.set(x as i32, fy, z as i32, GLOWCAP);
                }
            },
            Type::Hive => {
                if n % 3 == 0 {
                    self.grow(x, (q.y - 1) as f64, z, 0., 1., 0., (q.h + 3) as f64, 1.05, 0.7, COMB);
                } else if n % 3 == 1 {
                    self.eggs(q.x as f64 + 0.5 + cos(a) * q.hx as f64 * 0.7, q.y as f64, q.z as f64 + 0.5 + sin(a) * q.hz as f64 * 0.7, if q.use_ == Use::Boss { 5 } else { 3 });
                } else {
                    let v2 = 2. + self.r.next() * 1.6;
                    self.grow(x, q.y as f64 + q.h as f64 * 0.9, z, ix, -1., iz, v2, 0.7, 0.12, COMB);
                    let v3 = 1.6 + self.r.next();
                    self.grow(q.x as f64 + 0.5 + cos(a + 0.6) * q.hx as f64 * 0.6, (q.y + q.h) as f64, q.z as f64 + 0.5 + sin(a + 0.6) * q.hz as f64 * 0.6, 0., -1., 0., v3, 0.5, 0.1, COMB);
                }
            },
            Type::Mine => {
                if let Some(p) = self.wallside(q) {
                    self.set(p[0], p[1], p[2], sh(LOG_PINE, S_FENCE));
                    self.set(p[0], p[1] + 1, p[2], LANTERN);
                }
            },
            _ => {
                let v4 = 1.4 + self.r.next() * 1.4;
                self.grow(x, q.y as f64 - 0.8, z, ix, 1., iz, v4, 0.7, 0.15, STONE);
                if let Some(p) = self.wallside(q)
                    && self.r.n(2) == 0
                {
                    self.set(p[0], p[1], p[2], GLOWCAP);
                }
            },
        }
    }

    fn ore(&mut self, q: Room, mut n: i32) {
        let mut l = if self.kind == Type::Hive { vec![AMBER] } else if self.site.might < 0.4 { vec![COPPER, IRON, COAL, IRON] } else if self.site.might < 0.8 { vec![IRON, GOLD, SAPPHIRE, PESO_ORE] } else { vec![GOLD, DIAMOND, LUMINITE, PESO_DEEP] };
        {
            let mut i: i32 = 0;
            while i < n * 4 && n > 0 {
                'next1: {
                    let x = q.x + self.r.n(q.hx * 2 + 5) - q.hx - 2;
                    let z = q.z + self.r.n(q.hz * 2 + 5) - q.hz - 2;
                    let y = q.y + self.r.n(5);
                    let k = self.ix(x, y, z);
                    if k < 0 || self.vol.v[k as usize] as i32 != self.wall || (self.vol.r[k as usize] as i32) <= 0 {
                        break 'next1;
                    }
                    self.vol.v[k as usize] = l[self.r.n(l.len() as i32) as usize] as u16;
                    n -= 1;
                }
                i += 1;
            }
        }
    }

    fn lock(&mut self, l: Link, mut o: Lock) {
        for q in &o.bars {
            self.vol.set(self.f, q[0], q[1], q[2], q[3]);
        }
        let vault = self.d.rooms[l.b].use_ == Use::Vault;
        (o.need, o.word) = if vault { (2, 1) } else { (1, 0) };
        self.d.locks.push(o);
    }
    fn bars(&mut self, l: Link) {
        let mut o = Lock::default();
        let [a, b] = self.ends(l);
        let q = side(a, b) as usize;
        let (mx, mz) = ((a.x + b.x) / 2, (a.z + b.z) / 2);
        for s in -4..=4 {
            for y in a.y.min(b.y) - 1..=a.y.max(b.y) + 6 {
                let (x, z) = (mx + DZ[q] * s, mz + DX[q] * s);
                if self.vol.at(x, y, z).is_some_and(|i| (self.hollow[i] as f64) < 0.5 && self.vol.v[i] as i32 != NONE) {
                    o.bars.push([x, y, z, at(prop::BARS, if DX[q] != 0 { 1 } else { 3 }, 0)]);
                }
            }
        }
        self.lock(l, o);
    }
    /// The dark furniture of old places instead of the everyday kind, where it belongs.
    fn old(&self, id: i32, p: [i32; 4]) -> i32 {
        use home::*;
        let h = self.shade(p);
        let k = h * 7. % 1.;
        if h > 0.55 {
            return id;
        }
        match self.kind {
            Type::Crypt | Type::Temple | Type::Ice => match id {
                prop::VASES | prop::BONEPILE if k < 0.5 => OSSUARY_URN,
                prop::VASES | prop::BONEPILE if k < 0.7 => VIGIL_KNEELER,
                prop::STATUE => SAINT_RELIQUARY,
                prop::LECTERN => VIGIL_KNEELER,
                prop::CANDLES if k < 0.3 => SAINT_RELIQUARY,
                _ => id,
            },
            Type::Tower => match id {
                prop::BOTTLES => if k < 0.5 { STILLROOM_BENCH } else { APOTHECARY_DRAWERS },
                prop::MAPTABLE | prop::LECTERN => RAVEN_BUREAU,
                prop::CHAIR => MOURNING_SETTEE,
                prop::CRATE => VESPER_WARDROBE,
                prop::VASES => if k < 0.5 { CRYPT_MIRROR } else { OSSUARY_URN },
                _ => id,
            },
            Type::Fort => match id {
                prop::CAULDRON => IRON_COOKSTOVE,
                prop::RACK => FLETCHERS_RACK,
                prop::HAY => PILGRIM_COT,
                prop::BARREL => TAVERN_TAP,
                prop::DUMMY => TANNERS_FRAME,
                prop::CRATE if k < 0.4 => TITHE_COFFER,
                _ => id,
            },
            Type::Mine => match id {
                prop::BARREL => TAVERN_TAP,
                prop::SACKS => PILGRIM_COT,
                _ => id,
            },
            _ => id,
        }
    }
    fn shade(&self, p: [i32; 4]) -> f64 {
        let part = |v: i32, by: i64| (v as i64).wrapping_mul(by);
        let h = part(p[0] + self.site.x, 73428767) ^ part(p[2] + self.site.z, 912931) ^ part(p[1], 19349663);
        let h = (h ^ (h as u64 >> 13) as i64).wrapping_mul(1274126177);
        ((h ^ (h as u64 >> 16) as i64) & 0xffff) as f64 / 65536.
    }
    /// The room where the story lies open: the thing that wants its due, and the pages that tell of it.
    fn heart(&mut self, q: Room) {
        let id = match self.site.foe {
            Kind::Wolf => prop::BONEPILE,
            Kind::Gruk => prop::TROUGH,
            Kind::Glob => prop::CAULDRON,
            Kind::Skitter => prop::HIVE,
            _ => prop::ALTAR,
        };
        let floor = |d: &Self, x, z| if d.wild { d.floor(x, z, q.y + 2) } else { q.y };
        let mut y = floor(self, q.x, q.z);
        if y < 0 {
            y = q.y;
        }
        self.set(q.x, y, q.z, at(id, 3, 0));
        self.set(q.x, y - 1, q.z, RUNESTONE);
        self.d.marks[0] = Some([q.x, y, q.z]);
        let s = (0..4).rev().find(|&k| q.doors[k] == 0).unwrap_or(0);
        let seat = (2..5).find_map(|d| {
            let x = q.x + DX[s] * d + if DX[s] == 0 { 1 } else { 0 };
            let z = q.z + DZ[s] * d + if DZ[s] == 0 { 1 } else { 0 };
            let fy = floor(self, x, z);
            (fy >= 0 && self.open(x, fy, z) && !self.open(x, fy - 1, z)).then_some([x, fy, z])
        });
        let e = seat.unwrap_or([q.x + 2, y, q.z + 1]);
        self.set(e[0], e[1], e[2], at(prop::LECTERN, s as i32 ^ 1, 0));
        self.d.marks[1] = Some(e);
        self.put(q, if self.wild && self.kind != Type::Mine { GLOWCAP } else { prop::CANDLES }, if self.kind == Type::Roots { 7 } else { 3 });
        self.put(q, prop::VASES, 1);
    }

    fn passable(&self, v: i32) -> bool {
        let id = v & 255;
        v != NONE && (id == AIR || id == WATER || !self.f.solid(id) || matches!(id, prop::SPIKES | prop::WEB | prop::CANDLES | prop::RUG | prop::BARS) || self.f.hangs(id))
    }
    /// Can feet be here, with the bars open?
    fn feet(&self, x: i32, y: i32, z: i32) -> bool {
        self.vol.at(x, y, z).is_some_and(|i| self.passable(self.vol.v[i] as i32) && (self.vol.r[i] == 0 || self.vol.r[i] < -20)) && self.vol.get(x, y - 1, z) != NONE
    }
    /// The first place under a roof when one comes from outside.
    fn start(&self) -> Option<[i32; 3]> {
        let (s, e, top) = (&self.site, self.d.rooms[0], self.top);
        if self.kind == Type::Tower {
            let door = self.d.marks[3].unwrap();
            return Some([s.x + (door[0] - s.x).signum() * 5, top, s.z + (door[2] - s.z).signum() * 5]);
        }
        if !self.wild {
            return Some([e.x + 2, top - 3, e.z - 3]);
        }
        let feet = |y: i32, shut: bool| self.feet(s.x, y, s.z) && !(shut && self.barred(s.x, y, s.z));
        (top - 8..=top + 3).rev().find(|&y| feet(y, true) && !feet(y - 1, true)).map(|y| [s.x, y, s.z])
    }
    fn barred(&self, x: i32, y: i32, z: i32) -> bool {
        self.vol.get(x, y, z) & 255 == prop::BARS && self.f.solid(prop::BARS)
    }
    /// Every place a walker can get to when the bars are open.
    fn walk(&self) -> HashSet<[i32; 3]> {
        let mut seen = HashSet::new();
        let Some(from) = self.start() else { return seen };
        let mut q = VecDeque::from([from]);
        seen.insert(from);
        while let Some(c) = q.pop_front() {
            let high = self.feet(c[0], c[1] + 2, c[2]);
            for e in 0..4 {
                for up in (-4..=1).rev() {
                    let [x, y, z] = [c[0] + DX[e], c[1] + up, c[2] + DZ[e]];
                    if up == 1 && !high || !self.feet(x, y, z) || !self.feet(x, y + 1, z) || self.feet(x, y - 1, z) {
                        continue;
                    }
                    if !(y..c[1]).all(|k| self.feet(x, k + 1, z)) {
                        continue;
                    }
                    if seen.insert([x, y, z]) {
                        q.push_back([x, y, z]);
                    }
                    break;
                }
            }
        }
        seen
    }

    fn people(&mut self) {
        self.reach = self.walk();
        let (main, m, kind) = (self.site.foe, self.site.might, self.kind);
        let magic = main == Kind::Boneling;
        let last = |u: Use| self.d.rooms.iter().rev().find(|q| q.use_ == u).copied();
        let (guard, boss) = (last(Use::Guard), last(Use::Boss));
        let golem = matches!(kind, Type::Crystal | Type::Forge | Type::Bunker) || kind == Type::Ice && m > 0.5;
        if let Some(q) = guard {
            self.live(q, if golem { Kind::Golem } else if kind == Type::Crypt { Kind::Sexton } else { main }, WARDEN, m + 0.35);
        }
        let keeper = match kind {
            Type::Crystal | Type::Forge | Type::Bunker => Kind::Golem,
            Type::Hive => Kind::Queen,
            Type::Tower => Kind::Lich,
            Type::Crypt if m > 0.45 => Kind::Lich,
            _ => main,
        };
        self.live(boss.expect("a room for the keeper"), keeper, BOSS, m + 0.8);
        // the warden is bit 0 and the keeper bit 1, see lock()
        if guard.is_none() {
            self.d.dwellers[0].id = 1;
        }
        for q in self.d.rooms.clone() {
            let some = |b: bool| if b { 1 } else { 0 };
            let empty = matches!(q.use_, Use::Entry | Use::Heart | Use::Vault);
            let n = match q.use_ {
                Use::Entry | Use::Heart | Use::Vault => 0,
                Use::Store => 1,
                Use::Guard => 1 + some(m > 0.5),
                Use::Boss => if kind == Type::Den { 2 } else { 1 + (m * 1.8) as i32 },
                Use::Hall => 1 + self.r.n(2) + some(m > 0.7),
            } + some(kind == Type::Hive && !empty);
            for _ in 0..n {
                let odd = self.r.next() < 0.28;
                let k = if !odd || kind == Type::Den || kind == Type::Hive {
                    main
                } else {
                    match kind {
                        Type::Temple => if self.r.next() < 0.5 { Kind::Wax } else { Kind::Glob },
                        Type::Mine | Type::Bunker => Kind::Gutter,
                        Type::Crystal | Type::Forge => Kind::Glob,
                        Type::Roots | Type::Fort if main == Kind::Glob => Kind::Boneling,
                        Type::Ice => if m > 0.3 { Kind::Lynx } else { Kind::Wolf },
                        Type::Crypt => Kind::Hound,
                        _ => main,
                    }
                };
                let caster = magic && k == main && self.r.next() < if kind == Type::Tower { 0.5 } else { 0.24 };
                let might = m * (0.6 + self.r.next() * 0.5);
                self.live(q, k, if caster { SORCERER } else { PLAIN }, might);
            }
        }
        if matches!(kind, Type::Fort | Type::Den | Type::Hive) || self.site.town.is_some() && kind != Type::Tower {
            let door = self.d.marks[3].unwrap();
            for _ in 0..2 {
                let a = self.r.next() * 6.283;
                self.r.next();
                let x = door[0] as f64 + cos(a) * 4. + 0.5;
                let z = door[2] as f64 + sin(a) * 4. + 0.5;
                let y = if self.site.deep { self.top.max(self.floor(x.floor() as i32, z.floor() as i32, self.top + 2)) } else { self.g.ground_y(x, z) + 1 };
                let id = (self.d.dwellers.len() as i32 + 1).min(62);
                self.d.dwellers.push(Dweller { at: [x, y as f64, z], kind: main, breed: self.breed, role: PLAIN, id, might: m * 0.6, out: true });
            }
        }
    }
    fn live(&mut self, q: Room, k: Kind, role: i32, might: f64) {
        if self.d.dwellers.len() > 58 {
            return;
        }
        let plain = k == Kind::Wolf && self.kind != Type::Ice || matches!(k, Kind::Lynx | Kind::Hound | Kind::Gutter | Kind::Wax | Kind::Sexton | Kind::Gruk);
        let breed = if plain { Breed::Plain } else { self.breed };
        let mut spot = [q.x as f64 + 0.5, q.y as f64, q.z as f64 + 1.5];
        for tr in 0..60 {
            let (hx, hz) = ((q.hx - 1).max(1), (q.hz - 1).max(1));
            let x = q.x + self.r.n(hx * 2 + 1) - hx;
            let z = q.z + self.r.n(hz * 2 + 1) - hz;
            let y = if self.wild { self.floor(x, z, q.y + 2) } else { q.y };
            if y < 0 || !self.reach.contains(&[x, y, z]) || !(0..3).all(|k| self.open(x, y + k, z)) || self.open(x, y - 1, z) {
                continue;
            }
            if matches!(self.vol.get(x, y - 1, z), LAVA | WATER) || self.kind == Type::Tower && !inside(x - self.site.x, z - self.site.z) {
                continue;
            }
            if tr < 30 && (k == Kind::Golem || role == BOSS) && (-1..=1).any(|b| (-1..=1).any(|a| !self.open(x + a, y, z + b) || !self.open(x + a, y + 2, z + b))) {
                continue;
            }
            spot = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
            break;
        }
        let id = match role {
            WARDEN => 0,
            BOSS => 1,
            _ => self.d.dwellers.len() as i32 + 1,
        };
        self.d.dwellers.push(Dweller { at: spot, kind: k, breed, role, id, might, out: false });
    }
}
