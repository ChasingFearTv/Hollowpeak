//! The chunks around the player: who makes them, who keeps them, who changes them and who saves the changes. World.java does the
//! same when it plays without Rust: change both.
//!
//! One thread, the one that draws, owns the Stream. Workers fill chunks and build meshes; what they finish waits in a list until
//! the owner looks at it. Everybody else may read cells through Shared::cells.
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::far;
use crate::gzip;
use crate::mesh_stage::OPEN;
use crate::mesher::{Finished, Mesher};
use crate::rivers::FALL;
use crate::rules::{Rules, library};
use crate::world::{Cell, World};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, RwLock};

const VOX: usize = CS * CS * H;
const COLS: usize = CS * CS;
/// Up to this distance in chunks, the parts of the ground that no daylight reaches are kept on the graphics card.
const DEEP: i32 = 6;
/// Chunks this close are always unpacked, and those further than COLD may be packed.
const WARM: i32 = 4;
const COLD: i32 = 6;
const FACES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]];
const REEDWALL: u16 = 196;
const RUG: u16 = 149;
/// Heights in a mesh are stored in steps of 1 / YS.
const YS: f32 = 120.;
/// First number of a saved world, and what has never changed since.
const SAVED: i32 = 0x4850_4b31;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
fn index(x: i32, y: i32, z: i32) -> usize {
    y as usize + H * ((x & 31) + 32 * (z & 31)) as usize
}

// ------------------------------------------------------------ chunks
pub struct Cells {
    pub t: Box<[u16]>,
    pub d: Box<[i8]>,
    /// Of every cell, once the chunk has been meshed: sky << 12 | warm << 8 | cool << 4 | open.
    pub light: Option<Box<[u16]>>,
}
enum Store {
    Warm(Cells),
    Cold(Box<[u8]>),
}
pub struct Held<'a>(std::sync::RwLockReadGuard<'a, Store>);
impl std::ops::Deref for Held<'_> {
    type Target = Cells;
    fn deref(&self) -> &Cells {
        match &*self.0 {
            Store::Warm(c) => c,
            Store::Cold(_) => unreachable!("held cells are never packed"),
        }
    }
}
/// A finished chunk. What belongs to its columns never changes.
pub struct Plot {
    pub at: Cell,
    pub tint: Vec<u8>,
    pub map: Vec<u8>,
    pub bio: Vec<u8>,
    pub level: Vec<i16>,
    pub flow: [Vec<i8>; 2],
    pub foam: Vec<u8>,
    pub falls: Vec<[f32; FALL]>,
    pub folk: Vec<i32>,
    store: RwLock<Store>,
    /// Somebody looked into it lately.
    pub used: AtomicU8,
    /// Goes up with every change of its cells or light.
    writes: AtomicU32,
}
impl Plot {
    fn new(c: &Chunk) -> Plot {
        Plot {
            at: (c.cx, c.cz),
            tint: c.tint.clone(),
            map: c.map.clone(),
            bio: c.bio.clone(),
            level: c.level.clone(),
            flow: c.flow.clone(),
            foam: c.foam.clone(),
            falls: c.falls.clone(),
            folk: c.folk.as_flattened().to_vec(),
            store: RwLock::new(Store::Warm(Cells { t: c.t.as_slice().into(), d: c.d.as_slice().into(), light: None })),
            used: AtomicU8::new(0),
            writes: AtomicU32::new(0),
        }
    }
    /// The cells, unchanged for as long as the answer lives. Whoever holds it must not ask for the same chunk again.
    pub fn hold(&self) -> Held<'_> {
        loop {
            let g = self.store.read().unwrap_or_else(PoisonError::into_inner);
            if let Store::Warm(_) = &*g {
                return Held(g);
            }
            drop(g);
            self.warm();
        }
    }
    /// Reads the cells, on any thread.
    pub fn read<R>(&self, f: impl FnOnce(&Cells) -> R) -> R {
        loop {
            if let Store::Warm(c) = &*self.store.read().unwrap_or_else(PoisonError::into_inner) {
                return f(c);
            }
            self.warm();
        }
    }
    fn write<R>(&self, f: impl FnOnce(&mut Cells) -> R) -> R {
        loop {
            if let Store::Warm(c) = &mut *self.store.write().unwrap_or_else(PoisonError::into_inner) {
                self.writes.fetch_add(1, Relaxed);
                return f(c);
            }
            self.warm();
        }
    }
    pub fn warm(&self) {
        let mut s = self.store.write().unwrap_or_else(PoisonError::into_inner);
        if let Store::Cold(b) = &*s {
            *s = Store::Warm(unpack(b));
        }
    }
    fn cold(&self) -> usize {
        match &*self.store.read().unwrap_or_else(PoisonError::into_inner) {
            Store::Warm(_) => 0,
            Store::Cold(b) => b.len(),
        }
    }
    fn pack(&self) -> Option<Box<[u8]>> {
        match &*self.store.read().unwrap_or_else(PoisonError::into_inner) {
            Store::Warm(c) => Some(pack(c)),
            Store::Cold(_) => None,
        }
    }
    /// Level of the open water in a column, sea included; 0 when it is dry.
    pub fn surface(&self, c: &Cells, x: i32, z: i32) -> f32 {
        let i = ((x & 31) + 32 * (z & 31)) as usize;
        let sea = crate::land::SEA as usize;
        let water = |y: usize| c.t[i * H + y] & 255 == WATER;
        if self.level[i] > 0 {
            self.level[i] as f32 / 64.
        } else if water(sea - 1) && !water(sea) {
            sea as f32 - 0.12
        } else {
            0.
        }
    }
}
/// The cells as runs of equal values, about a tenth of the size.
fn pack(c: &Cells) -> Box<[u8]> {
    fn runs<T: Copy + PartialEq>(a: &[T], o: &mut Vec<u8>, put: impl Fn(T, &mut Vec<u8>)) {
        for run in a.chunk_by(|x, y| x == y) {
            let mut n = run.len();
            while n > 127 {
                o.push(n as u8 | 128);
                n >>= 7;
            }
            o.push(n as u8);
            put(run[0], o);
        }
    }
    let mut o = Vec::with_capacity(1 << 17);
    o.push(u8::from(c.light.is_some()));
    let wide = |v: u16, o: &mut Vec<u8>| o.extend(v.to_le_bytes());
    runs(&c.t, &mut o, wide);
    runs(&c.d, &mut o, |v, o| o.push(v as u8));
    if let Some(l) = &c.light {
        runs(l, &mut o, wide);
    }
    o.into()
}
fn unpack(b: &[u8]) -> Cells {
    struct From<'a>(&'a [u8], usize);
    impl From<'_> {
        fn byte(&mut self) -> u8 {
            self.1 += 1;
            self.0[self.1 - 1]
        }
        fn list<T: Copy>(&mut self, value: impl Fn(&mut Self) -> T) -> Box<[T]> {
            let mut l = Vec::with_capacity(VOX);
            while l.len() < VOX {
                let (mut n, mut s) = (0, 0);
                loop {
                    let q = self.byte();
                    n |= ((q & 127) as usize) << s;
                    s += 7;
                    if q < 128 {
                        break;
                    }
                }
                let v = value(self);
                l.resize(l.len() + n, v);
            }
            l.into()
        }
    }
    let mut f = From(b, 1);
    let wide = |f: &mut From| u16::from_le_bytes([f.byte(), f.byte()]);
    let t = f.list(wide);
    let d = f.list(|f| f.byte() as i8);
    let light = (b[0] != 0).then(|| f.list(wide));
    Cells { t, d, light }
}

// ------------------------------------------------------------ work for others
/// What blocks look like at the moment.
struct Look {
    rules: Arc<Rules>,
    cubic: bool,
}
enum Work {
    Fill(Cell),
    Mesh { around: Box<[Arc<Plot>; 9]>, version: i32, group: i32, deep: bool, epoch: u32 },
    Far { key: Tile, epoch: u32 },
    Warm(Arc<Plot>),
    Pack(Arc<Plot>),
}
/// Level of detail 1 to 3, then the number of the tile.
type Tile = (i32, i32, i32);
/// A finished mesh with the numbers the renderer wants.
pub struct Mesh {
    pub day: [Box<[u32]>; 2],
    pub deep: [Box<[u32]>; 2],
    pub grass: Box<[u32]>,
    pub leaves: Box<[u32]>,
    /// As in Finished: solid indices of the lit part, cut-out, water, panes, panes in water.
    pub counts: [i32; 5],
    /// Lowest and highest place of both parts.
    pub span: [[f32; 2]; 2],
}
impl Mesh {
    fn of(f: &Finished) -> Mesh {
        let list = |l: &Vec<u32>| l.as_slice().into();
        let ys = YS;
        let c = f.counts;
        let mut y1 = c[6] as f32 / ys;
        if c[9] >= 0 {
            y1 = y1.max(c[9] as f32 / ys + 1.5);
        }
        Mesh {
            day: f.day.each_ref().map(list),
            deep: f.deep.each_ref().map(list),
            grass: list(&f.grass),
            leaves: list(&f.leaves),
            counts: std::array::from_fn(|i| c[i]),
            span: [[(c[5] as f32 / ys).min(y1), y1 + 1.], [c[7] as f32 / ys, c[8] as f32 / ys + 1.]],
        }
    }
}
struct Meshed {
    plot: Arc<Plot>,
    mesh: Option<Mesh>,
    light: Option<Box<[u16]>>,
    /// Lamps as x, y, z, colour and strength; furniture as x, y, z, voxel and side.
    lights: Vec<i32>,
    pieces: Vec<i32>,
    version: i32,
    group: i32,
    deep: bool,
    epoch: u32,
}
enum Outcome {
    Ready(Arc<Plot>),
    Failed(Cell),
    Meshed(Box<Meshed>),
    Tile(Tile, Option<Mesh>, u32),
    Warmed(Cell),
    Packed(Arc<Plot>, Option<Box<[u8]>>, u32),
}
struct Task {
    prio: i32,
    seq: u64,
    work: Work,
}
impl PartialEq for Task {
    fn eq(&self, o: &Task) -> bool {
        self.seq == o.seq
    }
}
impl Eq for Task {}
impl PartialOrd for Task {
    fn partial_cmp(&self, o: &Task) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Task {
    fn cmp(&self, o: &Task) -> std::cmp::Ordering {
        (self.prio, self.seq).cmp(&(o.prio, o.seq))
    }
}
/// Rooms that several threads use in turn, never more than a number of them at once.
struct Rooms<T> {
    idle: Mutex<(Vec<T>, usize)>,
    back: Condvar,
}
impl<T> Rooms<T> {
    fn new(most: usize) -> Rooms<T> {
        Rooms { idle: Mutex::new((Vec::new(), most)), back: Condvar::new() }
    }
    fn with<R>(&self, new: impl FnOnce() -> T, f: impl FnOnce(&mut T) -> R) -> R {
        let mut g = lock(&self.idle);
        while g.1 == 0 {
            g = self.back.wait(g).unwrap_or_else(PoisonError::into_inner);
        }
        g.1 -= 1;
        let room = g.0.pop();
        drop(g);
        let mut room = room.unwrap_or_else(new);
        let r = f(&mut room);
        let mut g = lock(&self.idle);
        g.0.push(room);
        g.1 += 1;
        drop(g);
        self.back.notify_one();
        r
    }
    fn keep(&self, n: usize) {
        lock(&self.idle).0.truncate(n);
    }
}
type Edits = HashMap<Cell, BTreeMap<i32, i32>>;

pub struct Shared {
    world: OnceLock<Arc<World>>,
    look: RwLock<Option<Arc<Look>>>,
    tasks: Mutex<(BinaryHeap<Reverse<Task>>, u64)>,
    bell: Condvar,
    closed: AtomicBool,
    done: Mutex<Vec<Outcome>>,
    /// What differs from the world as it was made, by chunk and cell: voxel | density << 16.
    edits: Mutex<Edits>,
    plots: RwLock<HashMap<Cell, Arc<Plot>>>,
    filling: AtomicI32,
    meshing: AtomicI32,
    flying: AtomicI32,
    epoch: AtomicU32,
    meshers: Rooms<Box<Mesher>>,
    fillers: Rooms<Box<Chunk>>,
}
impl Shared {
    /// A finished chunk, for any thread.
    pub fn plot(&self, k: Cell) -> Option<Arc<Plot>> {
        self.plots.read().unwrap_or_else(PoisonError::into_inner).get(&k).cloned()
    }
    /// A chunk that a check made.
    #[cfg(test)]
    pub fn put(&self, c: &mut Chunk) {
        self.plots.write().unwrap().insert((c.cx, c.cz), Arc::new(Plot::new(c)));
    }
    /// What blocks look like, and whether the ground is made of them.
    pub fn shown(&self) -> Option<(Arc<Rules>, bool)> {
        self.look.read().unwrap_or_else(PoisonError::into_inner).as_ref().map(|l| (l.rules.clone(), l.cubic))
    }
    pub fn hash(&self, a: i32, b: i32, c: i32) -> f64 {
        self.world.get().map_or(0.5, |w| w.n.hash(a, b, c))
    }
    fn submit(&self, prio: i32, work: Work) {
        let mut t = lock(&self.tasks);
        t.1 += 1;
        let seq = t.1;
        t.0.push(Reverse(Task { prio, seq, work }));
        drop(t);
        self.bell.notify_one();
    }
    fn finish(&self, o: Outcome) {
        lock(&self.done).push(o);
    }
    fn look(&self) -> Arc<Look> {
        self.look.read().unwrap_or_else(PoisonError::into_inner).clone().expect("nobody said what blocks look like")
    }
    /// One worker's life.
    fn run(&self) {
        lower();
        loop {
            let mut t = lock(&self.tasks);
            let work = loop {
                if self.closed.load(Relaxed) {
                    return;
                }
                match t.0.pop() {
                    Some(Reverse(t)) => break t.work,
                    None => t = self.bell.wait(t).unwrap_or_else(PoisonError::into_inner),
                }
            };
            drop(t);
            self.work(work);
        }
    }
    fn work(&self, w: Work) {
        match w {
            Work::Fill(k) => {
                let made = catch_unwind(AssertUnwindSafe(|| self.fill(k)));
                // a chunk that failed still counts as being made until Java hands it in
                match made {
                    Ok(p) => {
                        self.finish(Outcome::Ready(Arc::new(p)));
                        self.filling.fetch_sub(1, Relaxed);
                    }
                    Err(_) => self.finish(Outcome::Failed(k)),
                }
            }
            Work::Mesh { around, version, group, deep, epoch } => {
                let plot = around[4].clone();
                let made = catch_unwind(AssertUnwindSafe(|| self.mesh(&around, deep))).ok().flatten();
                let (mesh, light, lights, pieces) = made.map_or((None, None, Vec::new(), Vec::new()), |(m, l, a, b)| (Some(m), Some(l), a, b));
                self.finish(Outcome::Meshed(Box::new(Meshed { plot, mesh, light, lights, pieces, version, group, deep, epoch })));
                self.meshing.fetch_sub(1, Relaxed);
            }
            Work::Far { key, epoch } => {
                let made = catch_unwind(AssertUnwindSafe(|| self.far(key))).ok();
                self.finish(Outcome::Tile(key, made, epoch));
                self.flying.fetch_sub(1, Relaxed);
            }
            Work::Warm(p) => {
                p.warm();
                self.finish(Outcome::Warmed(p.at));
            }
            Work::Pack(p) => {
                let n = p.writes.load(Relaxed);
                let b = p.pack();
                self.finish(Outcome::Packed(p, b, n));
            }
        }
    }
    fn fill(&self, k: Cell) -> Plot {
        let (w, look) = (self.world.get().unwrap(), self.look());
        self.fillers.with(
            || Box::new(Chunk::new()),
            |c| {
                w.walk(|m| {
                    c.ground(w, m, &look.rules, k.0, k.1, look.cubic);
                    c.build(w, m);
                    c.grow(w, m);
                });
                self.touch(k, &mut c.t, &mut c.d);
                Plot::new(c)
            },
        )
    }
    /// Puts what somebody changed into a chunk as it was made, and lets lava next to water turn into stone.
    fn touch(&self, k: Cell, t: &mut [u16], d: &mut [i8]) {
        if let Some(e) = lock(&self.edits).get(&k) {
            for (&i, &q) in e {
                if (0..VOX as i32).contains(&i) {
                    t[i as usize] = q as u16;
                    d[i as usize] = (q >> 16) as i8;
                }
            }
        }
        for i in 0..VOX {
            if t[i] & 255 != LAVA {
                continue;
            }
            let (x, y, z) = (i / H % 32, i % H, i / H / 32);
            let wet = |there: bool, q: isize| there && t[(i as isize + q) as usize] & 255 == WATER;
            let (h, row) = (H as isize, H as isize * 32);
            if wet(x > 0, -h) || wet(x < 31, h) || wet(z > 0, -row) || wet(z < 31, row) || wet(y > 0, -1) || wet(y < H - 1, 1) {
                t[i] = OBSIDIAN;
            }
        }
    }
    #[allow(clippy::type_complexity)]
    fn mesh(&self, n: &[Arc<Plot>; 9], deep: bool) -> Option<(Mesh, Box<[u16]>, Vec<i32>, Vec<i32>)> {
        let (w, look) = (self.world.get().unwrap(), self.look());
        let me = &n[4];
        let (mesh, light) = self.meshers.with(
            || Box::new(Mesher::new()),
            |m| {
                m.start(&me.bio, me.falls.as_flattened());
                n.iter().for_each(|p| p.read(|c| m.cover(&c.t, &p.level)));
                for (k, p) in n.iter().enumerate() {
                    if !p.read(|c| m.tile(k, &c.t, &c.d, &p.tint, &p.level, [&p.flow[0], &p.flow[1]], &p.foam)) {
                        return None;
                    }
                }
                if !m.mesh(&look.rules, &w.n, me.at.0, me.at.1, look.cubic, deep) {
                    return None;
                }
                let mut light = vec![OPEN; VOX].into_boxed_slice();
                for (to, from) in light.chunks_exact_mut(H).zip(m.done.light.chunks_exact(m.done.lid)) {
                    to[..m.done.lid].copy_from_slice(from);
                }
                Some((Mesh::of(&m.done), light))
            },
        )?;
        Some((mesh, light, me.read(|c| lamps(me.at, &c.t, &look.rules)), pieces(n, &look.rules)))
    }
    fn far(&self, (lod, x, z): Tile) -> Mesh {
        let (w, look) = (self.world.get().unwrap(), self.look());
        let step = 1 << (2 * lod);
        let (x0, z0) = (x * step * 64, z * step * 64);
        let mut trees = Vec::new();
        if lod == 1 {
            w.walk(|k| (0..16 * 16).for_each(|q| trees.extend(w.trees_for(k, ((x0 >> 4) + q % 16, (z0 >> 4) + q / 16)).iter())));
        }
        self.meshers.with(
            || Box::new(Mesher::new()),
            |m| {
                far::tile(w, &look.rules, &mut m.w, x0, z0, step, 64, &trees);
                m.plain();
                Mesh::of(&m.done)
            },
        )
    }
}
/// Workers leave the processor to the game itself first.
fn lower() {
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        // safe with any thread's own handle
        unsafe { SetThreadPriority(GetCurrentThread(), -1) };
    }
}
/// The lamps of a chunk, at most 96.
fn lamps((cx, cz): Cell, t: &[u16], r: &Rules) -> Vec<i32> {
    const LISTED: [u16; 16] = [79, 252, 253, TORCH, LANTERN, LAMP, GLOWFRUIT, BIGGLOW, GLOWCAP, RUNESTONE, CRYSTAL_CYAN, CRYSTAL_PINK, MOONBLOOM, LUMINITE, EMBERITE, STARMETAL];
    let mut listed = [false; 256];
    LISTED.iter().for_each(|&i| listed[i as usize] = true);
    let mut a = Vec::new();
    let mut seen = 0;
    for (i, &v) in t.iter().enumerate() {
        let id = v & 255;
        if !listed[id as usize] {
            continue;
        }
        let q = r.what(v);
        let (warm, cool) = (r.warm[q] as i32, r.cool[q] as i32);
        if library(id as usize) && warm + cool == 0 {
            continue;
        }
        if matches!(id, GLOWCAP | MOONBLOOM | LUMINITE) {
            seen += 1;
            if seen % 3 != 1 {
                continue;
            }
        }
        let y = (i % H) as i32 + if id == BIGGLOW { 2 } else { 0 };
        let color = if warm >= cool { 0xff | 0xa8 << 8 | 0x54 << 16 } else if id == CRYSTAL_PINK { 0xf0 | 0x80 << 8 | 0xff << 16 } else { 0x74 | 0xec << 8 | 0xff << 16 };
        a.extend([cx * 32 + (i / H % 32) as i32, y, cz * 32 + (i / H / 32) as i32, color | warm.max(cool) << 24]);
        if a.len() == 96 * 4 {
            break;
        }
    }
    a
}
/// Furniture that is drawn as models: Furniture.find.
fn pieces(n: &[Arc<Plot>; 9], r: &Rules) -> Vec<i32> {
    // x and z count from the middle chunk
    let get = |x: i32, y: i32, z: i32| {
        let k = 4 + i32::from(x > 31) - i32::from(x < 0) + 3 * (i32::from(z > 31) - i32::from(z < 0));
        n[k as usize].read(|c| c.t[index(x, y, z)])
    };
    let solid = |x, y, z| r.full[get(x, y, z) as usize] != 0;
    let mut found = Vec::new();
    n[4].read(|c| {
        for (i, &v) in c.t.iter().enumerate() {
            let (id, s) = (v & 255, v >> 8 & 127);
            if r.own[id as usize] && !(id == GLASS && !(matches!(s, 0 | 12 | 13) || s >= 122)) && !(id == DOOR && s & 8 != 0) {
                found.push((i, v));
            }
        }
    });
    let mut a = Vec::with_capacity(found.len() * 4);
    for (i, v) in found {
        let (id, x, y, z) = (v & 255, (i / H % 32) as i32, (i % H) as i32, (i / H / 32) as i32);
        let mut q = v as i32;
        if r.props[id as usize].is_none() && r.kind[id as usize] != K_FIX {
            // which way something without a direction looks: into the open, with a wall behind it
            let (mut best, mut most) = (3, -1);
            for (k, (dx, dz)) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().enumerate().rev() {
                let s = if solid(x + dx, y, z + dz) { 0 } else { 2 } + i32::from(solid(x - dx, y, z - dz));
                if s > most {
                    (best, most) = (k as i32, s);
                }
            }
            q |= best << 16;
        }
        if id == REEDWALL {
            let on = |x, z| {
                let v = get(x, y, z) & 255;
                v == REEDWALL || r.kind[v as usize] == K_CUBE
            };
            q |= i32::from(on(x - 1, z)) << 16 | i32::from(on(x + 1, z)) << 17 | i32::from(on(x, z - 1)) << 18 | i32::from(on(x, z + 1)) << 19;
        }
        if id == BED {
            let (dx, dz) = [(-1, 0), (1, 0), (0, -1), (0, 1)][(q >> 16 & 3) as usize];
            if matches!(get(x + dx, y, z + dz) & 255, AIR | RUG) {
                q |= 1 << 18;
            }
        }
        a.extend([n[4].at.0 * 32 + x, y, n[4].at.1 * 32 + z, q]);
    }
    a
}

// ------------------------------------------------------------ the owner's side
/// What Java has to do, as numbers in a list: the code, then what belongs to it.
pub mod event {
    /// Take an object off the graphics card: its number.
    pub const REMOVE: i32 = 1;
    /// Note in the renderer's mask what is shown: x, z, bit, on.
    pub const BIT: i32 = 2;
    /// A chunk is forgotten: x, z.
    pub const GONE: i32 = 3;
    /// The cells of a chunk have moved: x, z.
    pub const MOVED: i32 = 4;
    /// The cells of a chunk were changed by hand: x, z.
    pub const EDITED: i32 = 5;
    /// A chunk is there: x, z.
    pub const READY: i32 = 6;
    /// A chunk could not be made here, or its mesh, or a tile of far land: x, z.
    pub const NO_CHUNK: i32 = 7;
    pub const NO_MESH: i32 = 8;
    pub const NO_TILE: i32 = 9;
}
use event::*;

struct Keep {
    plot: Option<Arc<Plot>>,
    version: i32,
    meshed: i32,
    job: i32,
    obj: i32,
    /// The part in the dark, or -1.
    deep_obj: i32,
    /// Whether the mesh on the graphics card, and the one being built, come with the dark part.
    deep: bool,
    job_deep: bool,
    packing: bool,
}
/// Something the renderer may take over.
pub enum Next {
    Chunk(Cell),
    Tile(Tile),
}
pub struct Stream {
    pub s: Arc<Shared>,
    threads: i32,
    chunks: HashMap<Cell, Keep>,
    /// Places around the player, the nearest first: x, z, squared distance.
    order: Vec<[i32; 3]>,
    view: i32,
    here: Cell,
    /// Where the player was when chunks were last let go.
    swept: Option<Cell>,
    beat: u32,
    calm: u32,
    pending: Vec<Cell>,
    depth: i32,
    groups: HashMap<i32, usize>,
    last_group: i32,
    held: BTreeMap<i32, Vec<Box<Meshed>>>,
    wait: VecDeque<Box<Meshed>>,
    tiles: HashMap<Tile, i32>,
    tile_wait: VecDeque<(Tile, Mesh)>,
    todo: VecDeque<(i32, Tile)>,
    /// Which group is being handed over at the moment, 0 for none.
    turn: i32,
    offered: Option<Next>,
    full: bool,
    pub meshed: i32,
    pub events: Vec<i32>,
    /// Lights and furniture of the chunk that was taken last.
    pub last: (Vec<i32>, Vec<i32>),
}

impl Stream {
    pub fn new(threads: i32) -> Stream {
        let s = Arc::new(Shared {
            world: OnceLock::new(),
            look: RwLock::new(None),
            tasks: Mutex::default(),
            bell: Condvar::new(),
            closed: AtomicBool::new(false),
            done: Mutex::default(),
            edits: Mutex::default(),
            plots: RwLock::default(),
            filling: AtomicI32::new(0),
            meshing: AtomicI32::new(0),
            flying: AtomicI32::new(0),
            epoch: AtomicU32::new(0),
            // builders are big: more of them at once gain nothing
            meshers: Rooms::new(18),
            fillers: Rooms::new(usize::MAX),
        });
        Stream {
            s,
            threads,
            chunks: HashMap::new(),
            order: Vec::new(),
            view: -1,
            here: (0, 0),
            swept: None,
            beat: 0,
            calm: 0,
            pending: Vec::new(),
            depth: 0,
            groups: HashMap::new(),
            last_group: 0,
            held: BTreeMap::new(),
            wait: VecDeque::new(),
            tiles: HashMap::new(),
            tile_wait: VecDeque::new(),
            todo: VecDeque::new(),
            turn: 0,
            offered: None,
            full: false,
            meshed: 0,
            events: Vec::new(),
            last: Default::default(),
        }
    }
    /// Says which world this is. The workers start with it.
    pub fn open(&mut self, w: Arc<World>) {
        if self.s.world.set(w).is_err() {
            return;
        }
        for i in 0..self.threads {
            let s = self.s.clone();
            std::thread::Builder::new().name(format!("land-{i}")).stack_size(8 << 20).spawn(move || s.run()).expect("no more threads");
        }
    }
    pub fn look(&mut self, rules: Arc<Rules>, cubic: bool) {
        *self.s.look.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(Look { rules, cubic }));
    }
    /// Stops all work and lets go of everything big, even if somebody still knows the world.
    pub fn close(&mut self) {
        let s = &self.s;
        s.closed.store(true, Relaxed);
        lock(&s.tasks).0.clear();
        s.bell.notify_all();
        s.plots.write().unwrap_or_else(PoisonError::into_inner).clear();
        lock(&s.done).clear();
        lock(&s.edits).clear();
        self.chunks.clear();
        self.tiles.clear();
        self.held.clear();
        self.wait.clear();
        self.tile_wait.clear();
        self.todo.clear();
    }

    // ---- cells
    pub fn plot(&self, x: i32, z: i32) -> Option<&Arc<Plot>> {
        self.chunks.get(&(x >> 5, z >> 5))?.plot.as_ref()
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> u16 {
        if y < 0 {
            return BEDROCK;
        }
        if y >= H as i32 {
            return AIR;
        }
        self.plot(x, z).map_or(BEDROCK | PLACED, |p| p.read(|c| c.t[index(x, y, z)]))
    }
    /// density: 0 keeps the natural value, -128 marks dug-out space.
    pub fn set(&mut self, x: i32, y: i32, z: i32, v: u16, density: i8) {
        if y < 1 || y >= H as i32 {
            return;
        }
        let Some(p) = self.plot(x, z).cloned() else { return };
        let i = index(x, y, z);
        let d = p.write(|c| {
            c.t[i] = v;
            if density != 0 {
                c.d[i] = density;
            }
            c.d[i]
        });
        lock(&self.s.edits).entry(p.at).or_default().insert(i as i32, v as i32 | (d as u8 as i32) << 16);
        self.pending.push((x, z));
        let id = v & 255;
        if id == WATER || id == LAVA {
            self.depth += 1;
            for [a, b, c] in FACES {
                let (a, b, c) = (x + a, y + b, z + c);
                let next = self.get(a, b, c) & 255;
                if id == WATER && next == LAVA {
                    self.set(a, b, c, OBSIDIAN, 0);
                }
                if id == LAVA && next == WATER {
                    self.set(x, y, z, OBSIDIAN, 0);
                    break;
                }
            }
            self.depth -= 1;
        }
        if self.depth == 0 {
            self.flush();
        }
    }
    pub fn begin(&mut self) {
        self.depth += 1;
    }
    pub fn end(&mut self) {
        self.depth -= 1;
        if self.depth == 0 {
            self.flush();
        }
    }
    /// Builds everything that changed anew, as one group: no seam ever shows.
    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let mut near = BTreeSet::new();
        for &(x, z) in &self.pending {
            for cz in z - 16 >> 5..=z + 16 >> 5 {
                near.extend((x - 16 >> 5..=x + 16 >> 5).map(|cx| (cx, cz)));
            }
        }
        let direct: BTreeSet<Cell> = self.pending.drain(..).map(|(x, z)| (x >> 5, z >> 5)).collect();
        self.last_group += 1;
        let group = self.last_group;
        let mut n = 0;
        for k in near {
            let Some(c) = self.chunks.get_mut(&k) else { continue };
            if c.plot.is_none() {
                continue;
            }
            c.version += 1;
            if c.obj >= 0 && self.mesh(k, 0, group) {
                n += 1;
            }
        }
        if n > 0 {
            self.groups.insert(group, n);
        }
        for (x, z) in direct {
            self.events.extend([EDITED, x, z]);
        }
    }

    // ---- streaming
    fn mesh(&mut self, k: Cell, prio: i32, group: i32) -> bool {
        let plot = |i: i32| self.chunks.get(&(k.0 - 1 + i % 3, k.1 - 1 + i / 3)).and_then(|c| c.plot.clone());
        let Some(around) = (0..9).map(plot).collect::<Option<Vec<_>>>() else { return false };
        let (dx, dz) = ((k.0 - self.here.0) as i64, (k.1 - self.here.1) as i64);
        let deep = dx * dx + dz * dz <= ((DEEP + 1) * (DEEP + 1)) as i64;
        let c = self.chunks.get_mut(&k).unwrap();
        c.job = c.version;
        c.job_deep = deep;
        let work = Work::Mesh { around: Box::new(around.try_into().ok().unwrap()), version: c.version, group, deep, epoch: self.s.epoch.load(Relaxed) };
        self.s.meshing.fetch_add(1, Relaxed);
        self.s.submit(prio, work);
        true
    }
    fn bit(&mut self, x: i32, z: i32, bit: i32, on: bool) {
        self.events.extend([BIT, x, z, bit, i32::from(on)]);
    }
    fn remove(&mut self, obj: i32) {
        if obj >= 0 {
            self.events.extend([REMOVE, obj]);
        }
    }
    /// Lava next to water in the chunk beside it, as soon as both are there.
    fn borders(&mut self, (cx, cz): Cell) {
        for [dx, _, dz] in &FACES[..4] {
            let (Some(a), Some(b)) = (self.plot(cx * 32, cz * 32).cloned(), self.plot((cx + dx) * 32, (cz + dz) * 32).cloned()) else { continue };
            let mut found = Vec::new();
            a.read(|a| {
                b.read(|b| {
                    for s in 0..32 {
                        let x = if *dx == 0 { s } else { 31 * i32::from(*dx > 0) };
                        let z = if *dz == 0 { s } else { 31 * i32::from(*dz > 0) };
                        let (u, v) = (index(x, 0, z), index(x + dx, 0, z + dz));
                        for y in 1..H {
                            let (p, q) = (a.t[u + y] & 255, b.t[v + y] & 255);
                            let at = (cx * 32 + x, y as i32, cz * 32 + z);
                            if p == LAVA && q == WATER {
                                found.push(at);
                            }
                            if q == LAVA && p == WATER {
                                found.push((at.0 + dx, at.1, at.2 + dz));
                            }
                        }
                    }
                })
            });
            for (x, y, z) in found {
                self.set(x, y, z, OBSIDIAN, 0);
            }
        }
    }
    /// The first half of a frame: takes in what the workers have finished. view in chunks.
    pub fn update(&mut self, x: f64, z: f64, view: i32) {
        self.here = (x.floor() as i32 >> 5, z.floor() as i32 >> 5);
        if view != self.view {
            self.view = view;
            let r = view + 1;
            let most = (view as f64 + 1.5) * (view as f64 + 1.5);
            self.order = (-r..=r).flat_map(|z| (-r..=r).map(move |x| [x, z, x * x + z * z])).filter(|o| o[2] as f64 <= most).collect();
            self.order.sort_by_key(|o| o[2]);
        }
        let done = std::mem::take(&mut *lock(&self.s.done));
        let epoch = self.s.epoch.load(Relaxed);
        let mut new = Vec::new();
        for o in done {
            match o {
                Outcome::Ready(p) => {
                    let k = p.at;
                    let Some(c) = self.chunks.get_mut(&k) else { continue };
                    c.plot = Some(p.clone());
                    self.s.plots.write().unwrap_or_else(PoisonError::into_inner).insert(k, p);
                    self.events.extend([READY, k.0, k.1]);
                    new.push(k);
                }
                Outcome::Failed(k) => self.events.extend([NO_CHUNK, k.0, k.1]),
                Outcome::Meshed(m) if m.epoch != epoch => {}
                Outcome::Meshed(m) => {
                    if m.mesh.is_none() {
                        self.events.extend([NO_MESH, m.plot.at.0, m.plot.at.1]);
                    }
                    if m.group > 0 {
                        self.held.entry(m.group).or_default().push(m);
                    } else {
                        self.wait.push_back(m);
                    }
                }
                Outcome::Tile(k, Some(m), e) if e == epoch => self.tile_wait.push_back((k, m)),
                Outcome::Tile(k, None, _) => self.events.extend([NO_TILE, k.1 * (64 << (2 * k.0)), k.2 * (64 << (2 * k.0))]),
                Outcome::Tile(..) => {}
                Outcome::Warmed(k) => self.settle(k),
                Outcome::Packed(p, b, n) => {
                    let k = p.at;
                    self.settle(k);
                    let far = (k.0 - self.here.0).abs().max((k.1 - self.here.1).abs()) > WARM;
                    if let Some(b) = b
                        && far
                        && self.chunks.get(&k).and_then(|c| c.plot.as_ref()).is_some_and(|q| Arc::ptr_eq(q, &p))
                    {
                        let mut s = p.store.write().unwrap_or_else(PoisonError::into_inner);
                        if p.writes.load(Relaxed) == n {
                            *s = Store::Cold(b);
                            self.events.extend([MOVED, k.0, k.1]);
                        }
                    }
                }
            }
        }
        self.begin();
        new.into_iter().for_each(|k| self.borders(k));
        self.end();
        self.thrift();
        self.turn = 0;
        self.full = false;
    }
    fn settle(&mut self, k: Cell) {
        if let Some(c) = self.chunks.get_mut(&k) {
            c.packing = false;
        }
    }
    fn far_from(&self, k: Cell) -> i32 {
        (k.0 - self.here.0).abs().max((k.1 - self.here.1).abs())
    }
    /// Is nobody going to read this chunk for a mesh soon?
    fn finished(&self, k: Cell) -> bool {
        let (dx, dz) = (k.0 - self.here.0, k.1 - self.here.1);
        dx * dx + dz * dz > self.view * self.view || self.chunks.get(&k).is_some_and(|c| c.plot.is_some() && c.meshed == c.version)
    }
    /// Builders are given back when it is calm, and chunks nobody is near are packed.
    fn thrift(&mut self) {
        if lock(&self.s.tasks).0.is_empty() && self.s.meshing.load(Relaxed) == 0 {
            self.calm += 1;
            if self.calm == 600 {
                self.s.meshers.keep(3);
                self.s.fillers.keep(3);
            }
        } else {
            self.calm = 0;
        }
        self.beat += 1;
        if self.beat % 12 != 0 {
            return;
        }
        let mut room = 48;
        let all: Vec<Cell> = self.chunks.keys().copied().collect();
        for k in all {
            let c = &self.chunks[&k];
            let Some(p) = c.plot.clone().filter(|_| !c.packing) else { continue };
            let d = self.far_from(k);
            let cold = p.cold() > 0;
            let work = if d <= WARM {
                if !cold {
                    continue;
                }
                (4, Work::Warm(p))
            } else {
                if p.used.swap(0, Relaxed) != 0 || d <= COLD || cold || room == 0 || !(0..9).all(|i| self.finished((k.0 - 1 + i % 3, k.1 - 1 + i / 3))) {
                    continue;
                }
                room -= 1;
                (6, Work::Pack(p))
            };
            self.chunks.get_mut(&k).unwrap().packing = true;
            self.s.submit(work.0, work.1);
        }
    }
    /// Would this mesh still change anything?
    fn wanted(&self, m: &Meshed) -> bool {
        let Some(c) = self.chunks.get(&m.plot.at) else { return false };
        // A distant mesh closes dark passages with plugs. It is replaced as a whole when somebody comes closer, otherwise the plugs
        // would stand in front of what lies behind.
        m.mesh.is_some() && c.plot.as_ref().is_some_and(|p| Arc::ptr_eq(p, &m.plot)) && m.version >= c.meshed && (m.version != c.meshed || c.obj < 0 || m.deep && !c.deep)
    }
    /// The next mesh for the graphics card: edits first, whole groups at once, then chunks, then far land.
    pub fn next(&mut self) -> Option<&Next> {
        self.offered = None;
        if self.full {
            return None;
        }
        loop {
            if self.turn == 0 {
                self.turn = self.held.iter().find(|(g, l)| self.groups.get(g).is_none_or(|n| l.len() >= *n)).map_or(0, |(g, _)| *g);
            }
            if self.turn != 0 {
                let l = self.held.get_mut(&self.turn).unwrap();
                let Some(m) = l.last() else {
                    self.held.remove(&self.turn);
                    self.groups.remove(&self.turn);
                    self.turn = 0;
                    continue;
                };
                let k = m.plot.at;
                if !self.wanted(&self.held[&self.turn][self.held[&self.turn].len() - 1]) {
                    self.held.get_mut(&self.turn).unwrap().pop();
                    continue;
                }
                self.offered = Some(Next::Chunk(k));
                break;
            }
            if let Some(m) = self.wait.front() {
                if !self.wanted(m) {
                    self.wait.pop_front();
                    continue;
                }
                self.offered = Some(Next::Chunk(m.plot.at));
                break;
            }
            let k = self.tile_wait.front()?.0;
            if !self.tiles.contains_key(&k) {
                self.tile_wait.pop_front();
                continue;
            }
            self.offered = Some(Next::Tile(k));
            break;
        }
        self.offered.as_ref()
    }
    /// The mesh that next() spoke of.
    pub fn offer(&self) -> Option<&Mesh> {
        match self.offered.as_ref()? {
            Next::Chunk(_) if self.turn != 0 => self.held[&self.turn].last()?.mesh.as_ref(),
            Next::Chunk(_) => self.wait.front()?.mesh.as_ref(),
            Next::Tile(_) => Some(&self.tile_wait.front()?.1),
        }
    }
    /// Says that the renderer took it over under these numbers. Below 0: it has no room, try again next frame.
    pub fn taken(&mut self, id: i32, low: i32) {
        let Some(o) = self.offered.take() else { return };
        if id < 0 {
            self.full = true;
            if self.turn != 0 {
                // the rest of the group follows as soon as it can
                self.groups.insert(self.turn, self.held[&self.turn].len());
                self.turn = 0;
            }
            return;
        }
        match o {
            Next::Chunk(k) => {
                let m = if self.turn != 0 { self.held.get_mut(&self.turn).unwrap().pop() } else { self.wait.pop_front() }.unwrap();
                let c = self.chunks.get_mut(&k).unwrap();
                let (old, old_low) = (std::mem::replace(&mut c.obj, id), std::mem::replace(&mut c.deep_obj, low));
                c.deep = m.deep;
                c.meshed = m.version;
                let Meshed { plot, light, lights, pieces, .. } = *m;
                plot.write(|c| c.light = light);
                self.last = (lights, pieces);
                self.remove(old_low);
                self.remove(old);
                if old < 0 {
                    self.bit(k.0, k.1, 1, true);
                    self.meshed += 1;
                }
                self.events.extend([MOVED, k.0, k.1]);
            }
            Next::Tile(k) => {
                self.tile_wait.pop_front();
                self.tiles.insert(k, id);
                if k.0 < 3 {
                    self.bit(k.1, k.2, 2 * k.0, true);
                }
            }
        }
    }
    /// The second half of a frame: asks for what is missing and lets go of what is far away. far and horizon count tiles.
    pub fn plan(&mut self, x: f64, z: f64, far: i32, horizon: i32) {
        let back = (self.wait.len() + lock(&self.s.done).len()) as i32;
        let (fills, meshes) = (if back > 60 { 0 } else { self.threads * 4 }, (self.threads * 3 - back).max(0));
        let near = self.view * self.view;
        for i in 0..self.order.len() {
            let [dx, dz, d] = self.order[i];
            let k = (self.here.0 + dx, self.here.1 + dz);
            match self.chunks.get(&k) {
                None => {
                    if self.s.filling.load(Relaxed) >= fills {
                        break;
                    }
                    self.chunks.insert(k, Keep { plot: None, version: 0, meshed: -1, job: -1, obj: -1, deep_obj: -1, deep: false, job_deep: false, packing: false });
                    self.s.filling.fetch_add(1, Relaxed);
                    self.s.submit(10 + d, Work::Fill(k));
                }
                Some(c) if c.plot.is_some() && d <= near && (c.job != c.version || !c.job_deep && d <= DEEP * DEEP) && self.s.meshing.load(Relaxed) < meshes => {
                    self.mesh(k, 8 + d, 0);
                }
                _ => {}
            }
        }
        if self.swept != Some(self.here) {
            self.swept = Some(self.here);
            self.sweep();
            self.want(x, z, far, horizon);
        }
        // far land is built bit by bit, never more than the graphics card can take over soon
        while self.s.flying.load(Relaxed) + (self.tile_wait.len() as i32) < 40 {
            let Some((prio, key)) = self.todo.pop_front() else { break };
            if self.tiles.contains_key(&key) {
                self.s.flying.fetch_add(1, Relaxed);
                self.s.submit(prio, Work::Far { key, epoch: self.s.epoch.load(Relaxed) });
            }
        }
    }
    fn sweep(&mut self) {
        let keep = (self.view + 3) * (self.view + 3);
        let all: Vec<(Cell, i32)> = self.chunks.keys().map(|&k| (k, (k.0 - self.here.0).pow(2) + (k.1 - self.here.1).pow(2))).collect();
        for (k, d) in all {
            let c = self.chunks.get_mut(&k).unwrap();
            if d > (DEEP + 2) * (DEEP + 2) {
                (c.deep, c.job_deep) = (false, false);
                let low = std::mem::replace(&mut c.deep_obj, -1);
                self.remove(low);
            }
            let c = &self.chunks[&k];
            if d <= keep || c.plot.is_none() {
                continue;
            }
            let c = self.chunks.remove(&k).unwrap();
            if c.obj >= 0 {
                self.remove(c.obj);
                self.bit(k.0, k.1, 1, false);
                self.meshed -= 1;
            }
            self.s.plots.write().unwrap_or_else(PoisonError::into_inner).remove(&k);
            self.events.extend([GONE, k.0, k.1]);
        }
    }
    /// Which tiles of far land there should be.
    fn want(&mut self, x: f64, z: f64, far: i32, horizon: i32) {
        let mut want = HashSet::new();
        let mut todo: Vec<(i32, Tile)> = self.todo.drain(..).collect();
        for (lod, r, cost) in [(1, 5, 4), (2, far, 10), (3, horizon, 20)] {
            let size = f64::from(64 << (2 * lod));
            let (tx, tz) = ((x / size).floor() as i32, (z / size).floor() as i32);
            for dz in -r..=r {
                for dx in -r..=r {
                    let d = dx * dx + dz * dz;
                    if d as f64 > (r as f64 + 0.5) * (r as f64 + 0.5) {
                        continue;
                    }
                    let k = (lod, tx + dx, tz + dz);
                    want.insert(k);
                    if let std::collections::hash_map::Entry::Vacant(e) = self.tiles.entry(k) {
                        e.insert(-1);
                        todo.push((40 + d * cost, k));
                    }
                }
            }
        }
        todo.sort_by_key(|t| t.0);
        self.todo = todo.into();
        let gone: Vec<(Tile, i32)> = self.tiles.iter().filter(|(k, _)| !want.contains(k)).map(|(k, id)| (*k, *id)).collect();
        for (k, id) in gone {
            self.tiles.remove(&k);
            self.remove(id);
            if k.0 < 3 {
                self.bit(k.1, k.2, 2 * k.0, false);
            }
        }
    }
    /// The renderer's memory was made anew: everything has to be built again.
    pub fn again(&mut self) {
        self.s.epoch.fetch_add(1, Relaxed);
        self.meshed = 0;
        for c in self.chunks.values_mut() {
            (c.obj, c.deep_obj, c.deep, c.job_deep, c.job, c.meshed) = (-1, -1, false, false, -1, -1);
        }
        self.tiles.clear();
        self.todo.clear();
        self.wait.clear();
        self.tile_wait.clear();
        self.held.clear();
        self.groups.clear();
        self.events.clear();
        self.swept = None;
    }
    pub fn settled(&self) -> bool {
        let s = &self.s;
        let busy = [&s.filling, &s.meshing, &s.flying].iter().any(|n| n.load(Relaxed) != 0);
        !busy && self.meshed > 0 && lock(&s.done).is_empty() && self.wait.is_empty() && self.tile_wait.is_empty() && self.todo.is_empty() && lock(&s.tasks).0.is_empty()
    }
    /// How many chunks are packed, how many there are, and the mean size of a packed one.
    pub fn packing(&self) -> [i64; 3] {
        let (mut n, mut size) = (0, 0);
        for c in self.chunks.values() {
            let b = c.plot.as_ref().map_or(0, |p| p.cold()) as i64;
            n += i64::from(b > 0);
            size += b;
        }
        [n, self.chunks.len() as i64, if n == 0 { 0 } else { size / n }]
    }
    pub fn count(&self) -> i32 {
        self.chunks.len() as i32
    }
    /// A chunk that Java had to make.
    pub fn give(&mut self, c: &mut Chunk) {
        self.s.touch((c.cx, c.cz), &mut c.t, &mut c.d);
        self.s.finish(Outcome::Ready(Arc::new(Plot::new(c))));
        self.s.filling.fetch_sub(1, Relaxed);
    }

    // ---- saving: only what differs from the world as it was made
    /// Writes beside the old file first, reads that again and only then puts it in its place. Says whether blocks of the material
    /// library are among the changes.
    pub fn save(&self, to: &Path, seed: i32) -> Result<bool, String> {
        let mut o: Vec<u8> = Vec::new();
        let mut found = false;
        {
            let edits = lock(&self.s.edits);
            for v in [SAVED, seed, edits.len() as i32] {
                o.extend(v.to_be_bytes());
            }
            let mut keys: Vec<&Cell> = edits.keys().collect();
            keys.sort_unstable();
            for k in keys {
                let e = &edits[k];
                for v in [k.0, k.1, e.len() as i32] {
                    o.extend(v.to_be_bytes());
                }
                for (i, v) in e {
                    o.extend(i.to_be_bytes());
                    o.extend(v.to_be_bytes());
                    found |= library((v & 255) as usize);
                }
            }
        }
        let mut name = to.file_name().ok_or("no file name")?.to_os_string();
        name.push(".tmp");
        let new = to.with_file_name(name);
        let say = |e: std::io::Error| e.to_string();
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&new).map_err(say)?;
            f.write_all(&gzip::pack(&o)).map_err(say)?;
            f.sync_all().map_err(say)?;
        }
        if gzip::unpack(&std::fs::read(&new).map_err(say)?)? != o {
            return Err("what was written cannot be read again".into());
        }
        std::fs::rename(&new, to).map_err(say)?;
        Ok(found)
    }
    pub fn load(&mut self, from: &Path, seed: i32) -> Result<(), String> {
        let data = gzip::unpack(&std::fs::read(from).map_err(|e| e.to_string())?)?;
        let mut words = data.chunks_exact(4).map(|b| i32::from_be_bytes(b.try_into().unwrap()));
        let mut next = || words.next().ok_or("the saved world ends too early");
        if next()? != SAVED {
            return Err("not a Hollowpeak world".into());
        }
        if next()? != seed {
            return Err("Mismatched terrain and player seeds".into());
        }
        let mut all = Edits::new();
        for _ in 0..next()? {
            let k = (next()?, next()?);
            let n = next()?;
            let mut e = BTreeMap::new();
            for _ in 0..n {
                e.insert(next()?, next()?);
            }
            all.insert(k, e);
        }
        *lock(&self.s.edits) = all;
        Ok(())
    }
    /// All changes as one list: chunk, number of cells, then cell and value of each.
    pub fn changes(&self) -> Vec<i32> {
        lock(&self.s.edits).iter().flat_map(|(k, e)| [k.0, k.1, e.len() as i32].into_iter().chain(e.iter().flat_map(|(i, v)| [*i, *v]))).collect()
    }
    /// Chunks somebody has changed.
    pub fn changed(&self) -> Vec<i32> {
        lock(&self.s.edits).keys().flat_map(|k| [k.0, k.1]).collect()
    }
}
