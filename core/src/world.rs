//! A world as Rust keeps it: its noise, its kind, and what has been worked out about its waters. Shared by all threads.
use crate::build::facts::Facts;
use crate::build::plan::{Gen, Plan};
use crate::build::sites::{Den, Site, den_kind};
use crate::craters::Crater;
use crate::drainage;
use crate::ecology;
use crate::grove::Tree;
use crate::isles::Isle;
use crate::land::{Around, Style};
use crate::noise::Noise;
use crate::realm::{region, trail};
use crate::rivers::{Edge, Seg};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock, Weak};

pub type Cell = (i32, i32);

/// A column of land, Gen.Col.
#[derive(Clone, Copy)]
pub struct Col {
    pub h: f64,
    pub mm: f64,
    pub t: f64,
    pub hu: f64,
    pub v: f64,
    pub wd: f64,
    pub land: f64,
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub bio: i32,
    pub surface_bio: i32,
    /// Number of Ecology's profile, -1 for none.
    pub habitat: i32,
    pub moisture: f64,
    pub patch: f64,
    pub bank: f64,
    pub exposure: f64,
    pub tree: f64,
    pub river: f64,
    /// Water level, -1 when dry.
    pub wl: f64,
    /// Level above a fall.
    pub fall: f64,
    /// Distance to the water's edge.
    pub edge: f64,
    pub fx: f64,
    pub fz: f64,
    pub foam: f64,
    /// Level and half width of the nearest fresh water.
    pub near: f64,
    pub ww: f64,
    pub scar: f64,
}

impl Col {
    pub const DRY: Col = Col {
        h: 0., mm: 0., t: 0., hu: 0., v: 0., wd: 0., land: 0., r: 0., g: 0., b: 0., bio: 0, surface_bio: 0, habitat: -1, moisture: 0., patch: 0., bank: 0., exposure: 0., tree: 0.,
        river: 0., wl: -1., fall: 0., edge: 99., fx: 0., fz: 0., foam: 0., near: 0., ww: 0., scar: 0.,
    };
    /// How many numbers Java reads, in the order of Gen.read.
    pub const OUT: usize = 28;

    pub fn numbers(&self) -> [f64; Col::OUT] {
        let o = self;
        [
            o.h, o.mm, o.t, o.hu, o.v, o.wd, o.land, o.r, o.g, o.b, o.bio as f64, o.surface_bio as f64, o.habitat as f64, o.moisture, o.patch, o.bank, o.exposure, o.tree, o.river, o.wl, o.fall, o.edge, o.fx, o.fz, o.foam,
            o.near, o.ww, o.scar,
        ]
    }
}

/// A table that many threads read and few write.
pub struct Table<V>([RwLock<HashMap<Cell, V>>; 32]);

impl<V: Clone> Table<V> {
    pub fn new() -> Self {
        Table(std::array::from_fn(|_| RwLock::default()))
    }

    fn part(&self, k: Cell) -> &RwLock<HashMap<Cell, V>> {
        &self.0[((k.0.wrapping_mul(0x9e37_79b9u32 as i32) ^ k.1.wrapping_mul(0x85eb_ca6bu32 as i32)) as u32 >> 27) as usize]
    }

    pub fn get(&self, k: Cell) -> Option<V> {
        self.part(k).read().unwrap_or_else(PoisonError::into_inner).get(&k).cloned()
    }

    /// Keeps what another thread put there first: both are the same.
    pub fn put(&self, k: Cell, v: V, most: usize) -> V {
        let mut part = self.part(k).write().unwrap_or_else(PoisonError::into_inner);
        if part.len() >= most / 32 {
            part.clear();
        }
        part.entry(k).or_insert(v).clone()
    }

    /// Lets go of what is kept there if it is still that.
    fn forget(&self, k: Cell, that: impl Fn(&V) -> bool) {
        let mut part = self.part(k).write().unwrap_or_else(PoisonError::into_inner);
        if part.get(&k).is_some_and(that) {
            part.remove(&k);
        }
    }
}

/// Finished plans by kind and cell. One of a town or dungeon may own megabytes, so only the newest are held; others go when nobody
/// uses them any more and are made again when they are needed.
pub struct Plans {
    table: Table<Arc<OnceLock<Option<Weak<Plan>>>>>,
    recent: Mutex<(VecDeque<Arc<Plan>>, usize)>,
}
impl Plans {
    /// How many bytes the held ones may have together.
    const ROOM: usize = 192 << 20;

    fn hold(&self, p: &Arc<Plan>) {
        let mut r = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
        r.1 += p.weight();
        r.0.push_back(p.clone());
        while r.1 > Self::ROOM && r.0.len() > 1 {
            let old = r.0.pop_front().unwrap();
            r.1 -= old.weight();
        }
    }
}

pub struct World {
    id: u64,
    pub n: Noise,
    pub style: Style,
    /// Heights on the coarse grid, in blocks.
    pub heights: Table<Arc<[f32]>>,
    pub edges: Table<Arc<Edge>>,
    pub rivers: Table<Arc<[Seg]>>,
    pub tiles: Table<Arc<[Seg]>>,
    pub chasms: Table<Option<[f64; 3]>>,
    pub craters: Table<Option<Crater>>,
    pub isles: Table<Option<Arc<Isle>>>,
    /// Trees that could stand in a cell, and those that do.
    pub candidates: Table<Arc<[Tree]>>,
    pub trees: Table<Arc<[Tree]>>,
    pub sites: Table<Option<Arc<Site>>>,
    /// For realm/region.rs: settlements before they gave way to larger ones, cells of the large towns by block, and ruins.
    pub drafts: Table<Option<Arc<Site>>>,
    pub seats: Table<Option<Cell>>,
    pub fallen: Table<Option<Arc<Site>>>,
    /// For realm/trail.rs: trails by cell and direction, the way to the next large town, and the roads to the ruins.
    pub lines: Table<Option<Arc<crate::realm::trail::Line>>>,
    pub hubs: Table<Option<(Cell, Cell, f64)>>,
    pub losts: Table<Option<Arc<crate::realm::trail::Lost>>>,
    /// Dungeons by kind and cell, see World::den.
    pub dens: Table<Option<Arc<Den>>>,
    /// By kind and cell. Whoever asks first works it out, the others wait for it.
    pub plans: Plans,
    pub facts: Facts,
    /// Chunks somebody had changed before there were lairs, and before the lizard folk came: such buildings keep away from
    /// them. And whether nothing at all is built, for surveys of the land alone.
    pub before: OnceLock<(HashSet<Cell>, HashSet<Cell>, bool)>,
}

/// What one thread keeps at hand while it walks through a world.
#[derive(Default)]
pub struct Walker {
    world: u64,
    pub masses: Around<6>,
    pub isles: Around<3>,
    pub block: Option<(Cell, Arc<[f32]>)>,
    pub tile: Option<(Cell, Arc<[Seg]>)>,
    pub search: drainage::Search,
}

impl World {
    pub fn new(n: Noise, style: Style, facts: Facts) -> World {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        World {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            n,
            style,
            heights: Table::new(),
            edges: Table::new(),
            rivers: Table::new(),
            tiles: Table::new(),
            chasms: Table::new(),
            craters: Table::new(),
            isles: Table::new(),
            candidates: Table::new(),
            trees: Table::new(),
            sites: Table::new(),
            drafts: Table::new(),
            seats: Table::new(),
            fallen: Table::new(),
            lines: Table::new(),
            hubs: Table::new(),
            losts: Table::new(),
            dens: Table::new(),
            plans: Plans { table: Table::new(), recent: Mutex::default() },
            facts,
            before: OnceLock::new(),
        }
    }

    /// Lends the thread's walker, which starts afresh in every world. Java may come back in while it answers a question: it
    /// then gets a walker of its own.
    pub fn walk<R>(&self, work: impl FnOnce(&mut Walker) -> R) -> R {
        thread_local!(static WALKER: RefCell<Walker> = RefCell::default());
        let mut w = WALKER.take();
        if w.world != self.id {
            w = Walker { world: self.id, ..Walker::default() };
        }
        let done = work(&mut w);
        WALKER.set(w);
        done
    }

    /// What stands in a cell, by the numbers of Gen.FC: Gen.feature.
    pub fn plan(&self, m: &mut Walker, t: i32, k: Cell) -> Option<Arc<Plan>> {
        let key = (k.0 * 16 + t, k.1);
        let den = den_kind(t).and_then(|kind| self.den(m, kind, k));
        let mut make = || {
            let mut g = Gen::new(self, m);
            match t {
                1..=3 => g.landmark(t, k),
                0 if self.style.realms => g.settlement(k),
                0 => g.town(k),
                4..=6 => den.clone().map(|s| g.dungeon(s)),
                11 | 12 => den.clone().and_then(|s| g.vault(s)),
                region::RUIN => g.ruined(k),
                trail::TRAIL => g.trails(k),
                trail::BROKEN => g.broken_road(k),
                7 => g.summit(k),
                8 => g.place(k),
                9 => g.lair_place(k),
                10 => g.deepwell(k),
                _ => None,
            }
        };
        loop {
            let once = self.plans.table.get(key).unwrap_or_else(|| self.plans.table.put(key, Arc::default(), 32 * 256));
            let mut new = None;
            let kept = once.get_or_init(|| {
                new = make().map(Arc::new);
                new.as_ref().map(Arc::downgrade)
            });
            if let Some(p) = &new {
                self.plans.hold(p);
            }
            let Some(p) = kept else { return None };
            if let Some(p) = p.upgrade() {
                return Some(p);
            }
            self.plans.table.forget(key, |o| Arc::ptr_eq(o, &once));
        }
    }

    /// The finished land at a place, with rivers and lakes worked in: Gen.column.
    pub fn column(&self, m: &mut Walker, x: f64, z: f64, o: &mut Col) {
        self.land(m, x, z, o);
        if o.land > 0.02 {
            self.shape(m, x, z, o);
        }
        if self.style.ecology {
            ecology::banks(o, self.style.wilds);
        }
    }
}
