//! A finished plan: everything a building, a town or a dungeon changes in the land. Gen.Feature and Dungeon.Vol.
use super::blueprint::Blueprint;
use super::dressing::{self, Look};
use super::dungeon::Dungeon;
use super::facts::Facts;
use super::ids::*;
use super::place::Place;
use super::settle;
use super::summit::Summit;
use super::town::Town;
use crate::exact::hypot;
use crate::grove::round;
use crate::land::clamp;
use crate::realm::ruin::Ruin;
use crate::world::{Col, Walker, World};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub type Spot = (i32, i32);
/// Numbers for one inhabitant.
pub const FOLK: usize = 9;

/// A box of voxels that is laid over the land. NONE leaves the land alone; r is 0 for plain blocks, otherwise the density of round rock.
pub struct Vol {
    pub x0: i32,
    pub y0: i32,
    pub z0: i32,
    pub w: i32,
    pub h: i32,
    pub d: i32,
    pub v: Vec<u16>,
    pub r: Vec<i8>,
}
pub const NONE: i32 = 0x7fff;

impl Vol {
    pub fn new(a: [i32; 3], b: [i32; 3]) -> Vol {
        let y0 = a[1].max(3);
        let (w, h, d) = (b[0] - a[0] + 1, b[1].min(H - 4) - y0 + 1, b[2] - a[2] + 1);
        let n = (w * h * d) as usize;
        Vol { x0: a[0], y0, z0: a[2], w, h, d, v: vec![NONE as u16; n], r: vec![0; n] }
    }
    pub fn at(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let (x, y, z) = (x - self.x0, y - self.y0, z - self.z0);
        (x >= 0 && y >= 0 && z >= 0 && x < self.w && y < self.h && z < self.d).then(|| (y + self.h * (x + self.w * z)) as usize)
    }
    pub fn set(&mut self, f: &Facts, x: i32, y: i32, z: i32, id: i32) {
        if let Some(i) = self.at(x, y, z) {
            // small things leave the round floor as it is
            if self.r[i] >= 0 || id != AIR && !f.is(id, K_FIX) && !f.is(id, K_PLANT) {
                self.r[i] = 0;
            }
            self.v[i] = id as u16;
        }
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        self.at(x, y, z).map_or(NONE, |i| self.v[i] as i32)
    }
    pub fn rock(&mut self, x: i32, y: i32, z: i32, id: i32, dens: f64) {
        if let Some(i) = self.at(x, y, z) {
            self.v[i] = if dens > 0. { id as u16 } else { AIR as u16 };
            self.r[i] = (round(clamp(dens, -1., 1.) * 127.) | 1) as i8;
        }
    }
}

/// What a plan is about.
pub enum About {
    Landmark,
    Summit(Summit),
    Town(Town),
    Place(Place),
    Dungeon(Dungeon),
    Ruin(Ruin),
    Vault(Box<crate::realm::vault::Vault>),
    Trail(crate::realm::trail::Trail),
}

pub struct Plan {
    pub at: [i32; 3],
    /// Nothing may grow this close; 0 when it does not matter.
    pub clear: f64,
    /// x, y, z, voxel, density (0 for a plain block)
    pub cells: Vec<[i32; 5]>,
    pub folk: Vec<[i32; FOLK]>,
    /// Ground shaped up to the houses: height of the floor, distance * 100.
    pub soil: HashMap<Spot, [i32; 2]>,
    pub foot: HashSet<Spot>,
    /// Ground colour and small things on the natural ground: y, soil (0 keeps it), voxel, voxel above.
    pub paint: HashMap<Spot, [i32; 4]>,
    /// Taken ground, in steps of two blocks. Only for towns.
    pub busy: HashSet<Spot>,
    /// Smallest and largest x, smallest and largest z.
    pub reach: [i32; 4],
    pub vol: Option<Vol>,
    pub look: Look,
    pub about: About,
    /// Columns of realm/ that are brought to a height: what it was, what it will be.
    pub level: HashMap<Spot, [f32; 2]>,
    /// Columns that lie under water now, although the sea was not there before.
    pub flood: HashSet<Spot>,
    /// Numbers of the cells by chunk, in their order; made when the first chunk asks.
    pub index: OnceLock<HashMap<Spot, Vec<u32>>>,
}

impl Plan {
    pub fn new(at: [i32; 3], look: Look) -> Plan {
        Plan {
            at,
            clear: 0.,
            cells: Vec::new(),
            folk: Vec::new(),
            soil: HashMap::new(),
            foot: HashSet::new(),
            paint: HashMap::new(),
            busy: HashSet::new(),
            reach: [1 << 30, -(1 << 30), 1 << 30, -(1 << 30)],
            vol: None,
            look,
            about: About::Landmark,
            level: HashMap::new(),
            flood: HashSet::new(),
            index: OnceLock::new(),
        }
    }
    /// In the order in which Gen.Feature reads them.
    pub fn numbers(&self) -> Vec<f64> {
        let mut o: Vec<f64> = self.at.map(f64::from).into();
        let mut put = |n: usize, l: &mut dyn Iterator<Item = i32>| {
            o.push(n as f64);
            o.extend(l.map(f64::from));
        };
        put(0, &mut self.reach.into_iter());
        // Java never fills chunks with the plans of realm/, which are many times larger
        let all = self.look != "realm";
        let few = |n: usize| if all { n } else { 0 };
        put(few(self.cells.len()), &mut self.cells.as_flattened().iter().copied().take(few(usize::MAX)));
        put(self.folk.len(), &mut self.folk.as_flattened().iter().copied());
        put(few(self.soil.len()), &mut self.soil.iter().flat_map(|(k, v)| [k.0, k.1, v[0], v[1]]).take(few(usize::MAX)));
        put(few(self.foot.len()), &mut self.foot.iter().flat_map(|k| [k.0, k.1]).take(few(usize::MAX)));
        put(few(self.paint.len()), &mut self.paint.iter().flat_map(|(k, v)| [k.0, v[0], k.1, v[1], v[2], v[3]]).take(few(usize::MAX)));
        put(few(self.busy.len()), &mut self.busy.iter().flat_map(|k| [k.0, k.1]).take(few(usize::MAX)));
        let v = self.vol.as_ref();
        put(v.map_or(0, |_| 1), &mut v.map_or([0; 6], |v| [v.x0, v.y0, v.z0, v.w, v.h, v.d]).into_iter());
        o[3] = self.clear;
        match &self.about {
            About::Landmark => (),
            About::Summit(s) => s.numbers(&mut o),
            About::Town(t) => t.numbers(&mut o),
            About::Place(t) => t.numbers(&mut o),
            About::Dungeon(t) => t.numbers(&mut o),
            About::Ruin(t) => t.numbers(&mut o),
            About::Vault(t) => t.numbers(&mut o),
            About::Trail(t) => t.numbers(&mut o),
        }
        o
    }
    /// The cells of a chunk, in the order in which they were added.
    pub fn cells_of(&self, cx: i32, cz: i32) -> impl Iterator<Item = &[i32; 5]> {
        let index = self.index.get_or_init(|| {
            let mut o: HashMap<Spot, Vec<u32>> = HashMap::new();
            for (i, c) in self.cells.iter().enumerate() {
                o.entry((c[0] >> 5, c[2] >> 5)).or_default().push(i as u32);
            }
            o
        });
        index.get(&(cx, cz)).into_iter().flatten().map(|&i| &self.cells[i as usize])
    }
    /// About how many bytes it takes.
    pub fn weight(&self) -> usize {
        let maps = self.soil.len() * 18 + self.foot.len() * 9 + self.paint.len() * 26 + self.busy.len() * 9 + (self.level.len() + self.flood.len() / 2) * 18;
        1000 + self.cells.len() * 24 + self.folk.len() * 36 + maps + self.vol.as_ref().map_or(0, |v| v.v.len() * 3)
    }
    pub fn grow(&mut self, x: i32, z: i32) {
        let r = &mut self.reach;
        *r = [r[0].min(x), r[1].max(x), r[2].min(z), r[3].max(z)];
    }
    pub fn add(&mut self, x: i32, y: i32, z: i32, v: i32, d: i32) {
        if (2..=H - 3).contains(&y) {
            self.cells.push([x, y, z, v, d]);
            self.grow(x, z);
        }
    }
    pub fn paint(&mut self, x: i32, y: i32, z: i32, soil: i32, v: i32, up: i32) {
        if let Some(o) = self.paint.get(&(x, z))
            && (soil == PATH && (o[1] == TILTH || o[2] != 0) || soil == 0 && o[1] != 0)
        {
            return;
        }
        self.paint.insert((x, z), [y, soil, v, up]);
        self.grow(x, z);
    }
    /// Nothing may grow between these corners.
    pub fn busy(&mut self, x0: i32, z0: i32, x1: i32, z1: i32) {
        for z in z0 >> 1..=z1 >> 1 {
            self.busy.extend((x0 >> 1..=x1 >> 1).map(|x| (x, z)));
        }
    }
}

/// A world and the thread that walks through it, which everything that plans needs.
pub struct Gen<'a> {
    pub w: &'a World,
    pub m: &'a mut Walker,
    pub c: Col,
}

impl<'a> Gen<'a> {
    pub fn new(w: &'a World, m: &'a mut Walker) -> Gen<'a> {
        Gen { w, m, c: Col::DRY }
    }
    pub fn column(&mut self, x: f64, z: f64) -> &Col {
        self.w.column(self.m, x, z, &mut self.c);
        &self.c
    }
    pub fn ground_y(&mut self, x: f64, z: f64) -> i32 {
        (self.column(x, z).h - 0.5).floor() as i32
    }

    /// Sets a building down at a place, with its foundations, and shapes the ground towards it: Gen.stamp.
    pub fn stamp(&mut self, p: &mut Plan, b: &Blueprint, x: i32, y: i32, z: i32, turns: i32) {
        let f = &self.w.facts;
        let mut b = b.rotated(f, turns);
        if self.w.style.wilds {
            dressing::dress(self.w, p, &mut b, x, z);
        }
        let mut low: HashMap<Spot, i32> = HashMap::new();
        for c in &b.cells {
            p.add(x + c[0], y + c[1], z + c[2], c[3], 0);
            if c[3] != AIR && !f.hangs(c[3]) && !f.is(c[3], K_PLANT) {
                low.entry((x + c[0], z + c[2])).and_modify(|l| *l = c[1].min(*l)).or_insert(c[1]);
            }
        }
        low.retain(|_, l| *l <= 0);
        for (&(cx, cz), &l) in &low {
            p.foot.insert((cx, cz));
            let mut deep: f64 = 1e9;
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let own = dx == 0 && dz == 0;
                    if !own && low.contains_key(&(cx + dx, cz + dz)) {
                        continue;
                    }
                    let h = self.column((cx + dx) as f64 + 0.5, (cz + dz) as f64 + 0.5).h;
                    deep = deep.min(if own { h } else { settle::target(h, y as f64, if dx != 0 && dz != 0 { 0.7 } else { 0.5 }) });
                }
            }
            let mut yy = y + l - 1;
            while (yy + 1) as f64 > deep - 0.6 && yy > y - 12 {
                p.add(cx, yy, cz, COBBLE, 0);
                yy -= 1;
            }
            for dz in -6i32..=6 {
                for dx in -6i32..=6 {
                    let q = (cx + dx, cz + dz);
                    if low.contains_key(&q) {
                        continue;
                    }
                    let side = |v: i32| (v.abs() as f64 - 0.5).max(0.);
                    let d = (100. * hypot(side(dx), side(dz))) as i32;
                    if p.soil.get(&q).is_none_or(|o| d < o[1]) {
                        p.soil.insert(q, [y, d]);
                        p.grow(q.0, q.1);
                    }
                }
            }
        }
    }
}
