//! Deep places: crypts, abbeys and mints under the ground, and shelters, foundries and listening posts behind doors one can miss. The rooms
//! come from lattice.rs, what can be done there from puzzle.rs. A place is only used when the solver has found its way through it.
use super::lattice::{self, Lattice};
use super::lib::*;
use super::puzzle::{self, Act, Do, GOAL, Graph, Puzzle, SAINTS};
use crate::build::blueprint::{Blueprint, spin};
use crate::build::dungeon::{BOSS, Breed, Dungeon, Dweller, PLAIN, Room, Use, WARDEN};
use crate::build::facts::{Facts, at};
use crate::build::ids::*;
use crate::build::ids::{Den as D, OBSIDIAN};
use crate::exact::sin;
use crate::build::plan::{About, Gen, NONE, Plan, Vol};
use crate::build::sites::Den;
use crate::gen_rng::Rng;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

const SIDE: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];
/// How deep the work floors of a mint lie, and how deep the water stands in them.
const PIT: i32 = 5;
const DEEP: i32 = 3;

/// A room or a well where it lies in the world.
#[derive(Clone, Debug)]
pub struct Hall {
    pub name: &'static str,
    pub x: i32,
    pub z: i32,
    /// Level one walks on; of a well the lower end.
    pub y: i32,
    pub up: i32,
    pub hx: i32,
    pub hz: i32,
    pub h: i32,
    pub well: bool,
    ends: [i32; 2],
    /// Doorways: side and place along it.
    pub doors: Vec<(i32, i32)>,
    /// The landings of a well from the top down.
    pub rests: Vec<[i32; 3]>,
}
/// Blocks that change with the state of the puzzle.
#[derive(Clone, Copy)]
pub enum Show {
    /// What is there when it is so, and otherwise.
    If(When, i32, i32),
    /// A cell of a channel: half, tile, and the side it leads to (0 in the middle), with the floor that hides it and the dry channel.
    Arm(usize, usize, usize, u8, i32, i32),
}
#[derive(Clone, Copy)]
pub enum When {
    Gate(i32),
    Rung(u8),
    /// Under water: the east floor, or the west floor.
    Wet(bool),
    Root,
    Drain(usize),
    Load(u8),
    Flag(usize),
    Pressure(u8),
    Small(u8),
    Dial(usize, u8),
    Fits(usize),
}
/// A cell of the world as it has to be, and everything it may be.
pub struct Shown {
    pub at: [i32; 3],
    pub v: i32,
    pub any: [i32; 3],
}
pub struct Vault {
    pub dungeon: Dungeon,
    pub puzzle: Puzzle,
    pub halls: Vec<Hall>,
    pub ties: Vec<(usize, usize, i32)>,
    /// The doorways of every tie, inside both rooms.
    pub doors: Vec<[[i32; 3]; 2]>,
    pub acts: Vec<Act>,
    pub cells: Vec<([i32; 3], Show)>,
    /// Which of the lattices, for tests and the visit card.
    pub graph: usize,
    /// In front of the other way out.
    pub exit: Option<[i32; 3]>,
    /// The order in which the solver used things.
    pub way: Vec<Act>,
    pub states: usize,
}
impl Vault {
    pub fn rooms(&self) -> usize {
        self.halls.iter().filter(|h| !h.well).count()
    }
    fn is(&self, w: When, s: &[u8]) -> bool {
        match w {
            When::Gate(g) => self.puzzle.open(s, g),
            When::Rung(k) => s[0] > k || s[1] != 0,
            When::Wet(east) => (s[2] == 1) == east,
            When::Root => puzzle::flow(&s[2..]).root,
            When::Drain(h) => puzzle::flow(&s[2..]).drain[h],
            When::Load(k) => s[2] + 2 * s[3] + s[4] > k,
            When::Flag(i) => s[i] != 0,
            When::Pressure(k) => Puzzle::pressure(s) > k,
            When::Small(k) => s[6] + 2 * s[7] > k,
            When::Dial(k, q) => s[2 + k] == q,
            When::Fits(k) => matches!(&self.puzzle.kind, puzzle::Kind::Signal { bearing, .. } if s[2 + k] == bearing[k]),
        }
    }
    pub fn show(&self, s: &[u8]) -> Vec<Shown> {
        let f = matches!(self.puzzle.kind, puzzle::Kind::Abbey { .. }).then(|| puzzle::flow(&s[2..]));
        self.cells
            .iter()
            .map(|&(at, c)| match c {
                Show::If(w, a, b) => Shown { at, v: if self.is(w, s) { a } else { b }, any: [a, b, a] },
                Show::Arm(h, x, y, bit, floor, dry) => {
                    let m = puzzle::open_sides(h, x, y, &s[2..]);
                    let open = if bit == 0 { m != 0 } else { m & bit != 0 };
                    let wet = f.as_ref().is_some_and(|f| f.wet[h][y][x]);
                    Shown { at, v: if !open { floor } else if wet { WATER } else { dry }, any: [floor, WATER, dry] }
                },
            })
            .collect()
    }
    /// In the order in which Dungeon.java reads them, after everything it knows of every dungeon.
    pub fn numbers(&self, o: &mut Vec<f64>) {
        self.dungeon.numbers(o);
        o.push(self.rooms() as f64);
        for h in self.halls.iter().filter(|h| !h.well) {
            o.extend([h.x, h.y, h.z, h.hx, h.hz].map(f64::from));
            text(o, &h.name.replace('_', " "));
        }
        o.push(self.acts.len() as f64);
        for a in &self.acts {
            o.extend(a.at.map(f64::from));
            o.extend(a.stand.map(f64::from));
            text(o, &self.puzzle.ask(a.what));
        }
        // the order in which the solver used them, and the stairs behind the door
        o.push(self.way.len() as f64);
        o.extend(self.way.iter().map(|w| self.acts.iter().position(|a| a.at == w.at).unwrap_or(0) as f64));
        o.push(self.halls[0].rests.len() as f64);
        for r in &self.halls[0].rests {
            o.extend(r.map(f64::from));
        }
        o.push(self.exit.map_or(0., |_| 1.));
        o.extend(self.exit.unwrap_or_default().map(f64::from));
    }
    /// What the game is told after a use, or when it only wants to see how things stand (act -1): whether it is done, whether that was
    /// news, the state, the words, the cells.
    pub fn turn(&self, s: &[u8], act: i32) -> Vec<f64> {
        let was = if self.puzzle.sane(s) { s.to_vec() } else { self.puzzle.start() };
        let (now, word, good) = match self.acts.get(act.max(-1) as usize) {
            Some(a) if act >= 0 => {
                let q = self.puzzle.act(&was, a.what);
                (q.state, q.word, q.good)
            },
            _ => (was.clone(), String::new(), false),
        };
        let mut o = vec![self.puzzle.done(&now) as i32 as f64, (self.puzzle.done(&now) && !self.puzzle.done(&was)) as i32 as f64, good as i32 as f64, now.len() as f64];
        o.extend(now.iter().map(|&v| v as f64));
        text(&mut o, &word);
        let l = self.show(&now);
        o.push(l.len() as f64);
        for c in l {
            o.extend(c.at.map(f64::from));
            o.push(c.v as f64);
            o.extend(c.any.map(f64::from));
        }
        o
    }
}
pub fn text(o: &mut Vec<f64>, s: &str) {
    let n = o.len();
    o.push(0.);
    o.extend(s.encode_utf16().map(f64::from));
    o[n] = (o.len() - n - 1) as f64;
}

/// What a family is built of.
struct Stuff {
    wall: [i32; 3],
    floor: [i32; 2],
    way: i32,
    ceiling: i32,
    trim: i32,
    lamp: i32,
}
fn stuff(kind: D) -> Stuff {
    match kind {
        D::Abbey => Stuff { wall: [MOSSBOUND_RUINS, HEWN_LIMESTONE, MOSSBOUND_RUINS], floor: [CRACKED_FLAGSTONE, FOREST_MOSS], way: FIELDSTONE, ceiling: HEWN_LIMESTONE, trim: TANGLED_ROOTS, lamp: prop::WALL_LAMP },
        D::Mint => Stuff { wall: [DAMP_DUNGEON_WALL, POLISHED_GRANITE, DAMP_DUNGEON_WALL], floor: [LANE_COBBLESTONE, OXIDIZED_COPPER], way: LANE_COBBLESTONE, ceiling: BR_STONE, trim: OXIDIZED_COPPER, lamp: prop::WALL_LAMP },
        D::Refuge => Stuff { wall: [REINFORCED_CONCRETE, REINFORCED_CONCRETE, SERVICE_PANEL], floor: [DIAMOND_TREAD, REINFORCED_CONCRETE], way: DIAMOND_TREAD, ceiling: REINFORCED_CONCRETE, trim: RIVETED_STEEL, lamp: LAMP },
        D::Ember => Stuff { wall: [BR_SLATE, COLUMNAR_BASALT, RIVETED_STEEL], floor: [DIAMOND_TREAD, VOLCANIC_ASH], way: BRONZE_GRATE, ceiling: BR_SLATE, trim: RIVETED_STEEL, lamp: LAMP },
        D::Signal => Stuff { wall: [REINFORCED_CONCRETE, ALPINE_SLATE, SERVICE_PANEL], floor: [POLISHED_GRANITE, ALPINE_SLATE], way: DIAMOND_TREAD, ceiling: ALPINE_SLATE, trim: RIVETED_STEEL, lamp: LAMP },
        _ => Stuff { wall: [GOTHIC_ASHLAR, GOTHIC_ASHLAR, CRUMBLING_MASONRY], floor: [CRACKED_FLAGSTONE, MIDNIGHT_MARBLE], way: CRACKED_FLAGSTONE, ceiling: GOTHIC_ASHLAR, trim: TREFOIL_FRIEZE, lamp: prop::WALL_LAMP },
    }
}
/// The room with the reward, where the keeper waits, where the warden does, where the pages lie, where a second chest stands.
fn cast(kind: D) -> [&'static str; 5] {
    match kind {
        D::Abbey => ["seed_vault", "root_cellar", "cistern", "dormitory", "kitchen"],
        D::Mint => ["vault", "strongroom", "melting_house", "paymasters_lodge", "counting_room"],
        D::Refuge => ["reserve_vault", "generator", "dormitory", "reception", "cold_store"],
        D::Ember => ["foremans_vault", "casting_house", "engine_room", "tally_office", "coal_store"],
        D::Signal => ["record_vault", "signal_archive", "tone_laboratory", "captains_cabin", "radio_store"],
        _ => ["vault", "reliquary", "ossuary", "narthex", "undercroft"],
    }
}
/// What stands along the walls of a room, and what stands in rows in its middle (what, every so many blocks along and across).
fn decor(name: &str) -> (&'static [i32], Option<(i32, i32, i32)>) {
    use home::*;
    use prop::*;
    match name {
        "narthex" => (&[STATUE, CANDLES, STATUE, VASES], None),
        "nave" => (&[CANDLES, STATUE, WEB, CANDLES, BONEPILE], Some((BENCH_STONE, 3, 3))),
        "scriptorium" => (&[SHELF, SHELF, RAVEN_BUREAU, SHELF, CANDLES], Some((LECTERN, 4, 3))),
        "west_chapel" | "east_chapel" => (&[CANDLES, VASES, CANDLES], Some((VIGIL_KNEELER, 3, 3))),
        "bell_loft" => (&[CHAIN, CRATE, CHAIN], None),
        "choir" => (&[CANDLES, HARP, STATUE, CANDLES], Some((MOURNING_SETTEE, 4, 3))),
        "ossuary" => (&[BONEPILE, OSSUARY_URN, BONEPILE, OSSUARY_URN, BONEPILE], Some((COFFIN, 3, 3))),
        "reliquary" => (&[SAINT_RELIQUARY, CANDLES, SAINT_RELIQUARY, OSSUARY_URN], Some((BONE_ALTAR, 5, 4))),
        "undercroft" => (&[COFFIN, WEB, COFFIN, BONEPILE, WEB], Some((COFFIN, 4, 3))),
        "return_gallery" => (&[STATUE, WEB, VASES, WEB], None),
        "vault" | "strongroom" | "seed_vault" | "reserve_vault" | "foremans_vault" | "record_vault" => (&[TITHE_COFFER, VASES, CRATE, GOODS, SACKS], None),

        "gatehouse" => (&[SHRUB, BANNER, LOGPILE, IVY], None),
        "refectory" => (&[PANTRY_CUPBOARD, BARREL, SHELF, BARREL], Some((TABLE, 2, 3))),
        "dormitory" => (&[CHEST_OLD, COTTAGE_CLOCK, VESPER_WARDROBE], Some((PILGRIM_COT, 3, 3))),
        "kitchen" => (&[IRON_COOKSTOVE, PANTRY_CUPBOARD, BARREL, SACKS, CAULDRON, BUTTER_CHURN], Some((TABLE, 3, 3))),
        "infirmary" => (&[APOTHECARY_DRAWERS, BOTTLES, MOSSY_WASHSTAND, STILLROOM_BENCH], Some((PILGRIM_COT, 3, 3))),
        "chapter_house" => (&[CHAIR, CHAIR, STATUE, CHAIR, CHAIR, LECTERN], Some((CANDLES, 4, 4))),
        "library" => (&[SHELF, SHELF, SHELF, BOOK_NOOK, SHELF, LECTERN], Some((TABLE, 3, 3))),
        "root_cellar" => (&[BARREL, SACKS, CRATE, BARREL, GLOWCAP], Some((BARREL, 4, 4))),
        "cistern" => (&[BARREL, CAULDRON, GLOWCAP], None),
        "cloister" => (&[SHRUB, STATUE, IVY, SHRUB, CANDLES, SHRUB, FLOWERBOX, SHRUB], None),

        "gate_hall" => (&[SLIPPER_BENCH, BANNER, SLIPPER_BENCH, LECTERN], None),
        "clerks_office" => (&[SHELF, CLOVER_DESK, SHELF, RAVEN_BUREAU, SHELF], Some((TABLE, 3, 3))),
        "guard_room" => (&[RACK, DUMMY, PILGRIM_COT, RACK, BARREL], None),
        "accounting_hall" => (&[SHELF, TITHE_COFFER, SHELF, RAVEN_BUREAU], Some((CLOVER_DESK, 4, 4))),
        "sluice_works" => (&[BARREL, CRATE, GRINDSTONE, CHAIN], None),
        "assay_office" => (&[APOTHECARY_DRAWERS, BOTTLES, CAULDRON, STILLROOM_BENCH], Some((TABLE, 3, 3))),
        "counting_room" => (&[TITHE_COFFER, GOODS, SHELF, TITHE_COFFER], None),
        "melting_house" => (&[CAULDRON, ANVIL, FURNACE, FURNACE, CRATE, FURNACE], None),
        "paymasters_lodge" => (&[INGLENOOK_HEARTH, PILGRIM_COT, VESPER_WARDROBE, CLOVER_DESK], None),

        "vestibule" => (&[SLIPPER_BENCH, CRATE, SLIPPER_BENCH], None),
        "locker_room" => (&[VESPER_WARDROBE, VESPER_WARDROBE, VESPER_WARDROBE, SLIPPER_BENCH], None),
        "clinic" => (&[APOTHECARY_DRAWERS, MOSSY_WASHSTAND, BOTTLES], Some((PILGRIM_COT, 3, 3))),
        "inspection" => (&[SERVICE_BENCH, CRATE, SHELF], None),
        "security" => (&[RACK, CLOVER_DESK, RACK, CHAIR], None),
        "reception" => (&[COTTAGE_CLOCK, SLIPPER_BENCH, SHELF, CHAIR, CHAIR], Some((TABLE, 2, 5))),
        "orientation_theater" => (&[BANNER, SHELF, BANNER], Some((CHAIR, 2, 2))),
        "stair_hall" => (&[CRATE, BARREL, SLIPPER_BENCH], None),
        "commons" => (&[SHELF, HARP, BOOK_NOOK, COTTAGE_CLOCK, WILLOW_LOVESEAT], Some((ROUND_TEA_TABLE, 4, 3))),
        "nursery" => (&[PINE_CRADLE, DOLLS, PINE_CRADLE, DOLLS, SHELF], Some((BRAIDED_FOOTSTOOL, 3, 3))),
        "records" => (&[SHELF, SHELF, SHELF, RAVEN_BUREAU, SHELF], None),
        "laundry" => (&[MOSSY_WASHSTAND, COPPER_SOAKING_TUB, MOSSY_WASHSTAND, CRATE], None),
        "observation_gallery" => (&[SLIPPER_BENCH, TELESCOPE, SLIPPER_BENCH], None),
        "maintenance" => (&[BENCH, ANVIL, CRATE, SHELF, CHAIN], None),
        "generator" => (&[FURNACE, BARREL, FURNACE, BARREL], Some((M_IRON, 4, 4))),
        "pump_room" => (&[BARREL, CHAIN, BARREL, CRATE], None),
        "filtration" => (&[CAULDRON, BARREL, CAULDRON, BARREL], Some((OXIDIZED_COPPER, 3, 3))),
        "shelter_control" => (&[CHAIR, SHELF, CHAIR], None),
        "cold_store" => (&[CRATE, BARREL, CRATE, FISHRACK, CRATE], Some((CRATE, 3, 3))),
        "escape_stair" | "ridge_stair" | "freight_return" => (&[CRATE, SACKS, CRATE], None),

        "loading_bay" => (&[CRATE, CRATE, SACKS, CRATE, BARREL], None),
        "tally_office" => (&[CLOVER_DESK, SHELF, SHELF, CHAIR], None),
        "ore_store" => (&[SACKS, CRATE, SACKS, GOODS], Some((M_COPPER, 3, 3))),
        "sorting_floor" => (&[CRATE, SACKS, CRATE], Some((TABLE, 2, 4))),
        "kiln_room" => (&[FURNACE, FURNACE, LOGPILE, FURNACE, FURNACE, LOGPILE], None),
        "valve_school" => (&[SLIPPER_BENCH, SHELF, SLIPPER_BENCH], None),
        "canteen" => (&[IRON_COOKSTOVE, PANTRY_CUPBOARD, BARREL, SHELF], Some((TABLE, 3, 3))),
        "washroom" => (&[MOSSY_WASHSTAND, COPPER_SOAKING_TUB, MOSSY_WASHSTAND, MOSSY_WASHSTAND], None),
        "bunks" | "sleeping_quarters" => (&[VESPER_WARDROBE, SHELF, CHEST_OLD], Some((PILGRIM_COT, 3, 3))),
        "gauge_hall" => (&[SLIPPER_BENCH, SHELF], None),
        "second_feed" | "third_feed" | "fourth_feed" | "bypass" => (&[BARREL, CHAIN, CRATE], Some((OXIDIZED_COPPER, 5, 4))),
        "coal_store" => (&[SACKS, SACKS, CRATE], Some((OBSIDIAN_HEAP, 3, 3))),
        "engine_room" => (&[BARREL, ANVIL, CHAIN], Some((M_IRON, 4, 3))),
        "foundry" => (&[CAULDRON, ANVIL, CAULDRON, ANVIL], None),
        "casting_house" => (&[ANVIL, CRATE, GRINDSTONE, CAULDRON], Some((M_COPPER, 4, 4))),

        "hatch_room" => (&[CRATE, RACK, BARREL], None),
        "radio_store" => (&[CRATE, SHELF, CRATE, BARREL], Some((CRATE, 3, 3))),
        "weather_office" => (&[MAPTABLE, COTTAGE_CLOCK, SHELF, BOTTLES], Some((TABLE, 3, 3))),
        "communications" => (&[CLOVER_DESK, SHELF, CHAIR, SHELF], Some((SIGNAL_LIGHTS, 4, 4))),
        "mess" => (&[IRON_COOKSTOVE, PANTRY_CUPBOARD, BARREL], Some((TABLE, 3, 3))),
        "map_room" => (&[SHELF, MAPTABLE, SHELF], None),
        "battery_room" => (&[BARREL, CHAIN, BARREL], Some((OXIDIZED_COPPER, 3, 3))),
        "captains_cabin" => (&[PILGRIM_COT, CLOVER_DESK, VESPER_WARDROBE, TELESCOPE], None),
        "listening_array" => (&[CHAIN, SHELF, CHAIR, CHAIN], None),
        "west_antenna" | "east_antenna" | "far_antenna" => (&[CHAIN, CRATE], None),
        "tone_laboratory" => (&[HARP, BELL, SHELF, HARP, BOTTLES], Some((TABLE, 3, 3))),
        "cable_vault" => (&[CHAIN, CHAIN, CRATE, CHAIN], Some((OXIDIZED_COPPER, 3, 3))),
        "signal_archive" => (&[SHELF, SHELF, SHELF, RAVEN_BUREAU, SHELF], Some((SHELF, 3, 4))),
        _ => (&[CRATE], None),
    }
}
// things of the lists above that go by another name elsewhere
const BENCH_STONE: i32 = home::VIGIL_KNEELER;
const CHEST_OLD: i32 = prop::CRATE;
const SERVICE_BENCH: i32 = home::PORRIDGE_BENCH;
const OBSIDIAN_HEAP: i32 = prop::SACKS;

/// The way a corridor takes: a cell, the direction it is entered in, its level, and the shape of a step if there is one.
#[derive(Clone, Copy)]
struct Pace {
    x: i32,
    z: i32,
    dir: usize,
    y: i32,
    step: Option<usize>,
}
struct Build<'a, 'g> {
    g: &'a mut Gen<'g>,
    f: &'g Facts,
    s: Arc<Den>,
    p: Plan,
    vol: Vol,
    r: Rng,
    m: Stuff,
    kind: D,
    turns: i32,
    halls: Vec<Hall>,
    ties: Vec<(usize, usize, i32)>,
    doors: Vec<[[i32; 3]; 2]>,
    acts: Vec<Act>,
    cells: Vec<([i32; 3], Show)>,
    marks: [Option<[i32; 3]>; 4],
    /// Cells that have to stay free, with the room they are in.
    keep: Vec<(usize, [i32; 3])>,
    puzzle: Puzzle,
    /// Walls that have to stay as they were set.
    set: HashSet<[i32; 3]>,
}
type R<T> = Result<T, String>;
/// Materials of the library go by numbers of their own; as a voxel they look different.
fn voxel(f: &Facts, v: i32) -> i32 {
    // a door that looks to -z has a number like theirs
    if (LIB0..IDS).contains(&v) && v & 255 != DOOR { f.sh(v, 0) } else { v }
}

impl Gen<'_> {
    pub fn vault(&mut self, s: Arc<Den>) -> Option<Plan> {
        let mut r = Rng::of(s.seed.wrapping_mul(31).wrapping_add(7));
        let first = r.n(16) as usize;
        for k in 0..16 {
            // the other lattice, then other sides
            let n = first ^ k;
            if let Ok(p) = self.vault_as(&s, n & 1, n >> 1 & 1 == 1, (n >> 2) as i32) {
                return Some(p);
            }
        }
        None
    }
    /// One way to build it: which lattice, mirrored or not, turned.
    pub fn vault_as(&mut self, s: &Arc<Den>, graph: usize, flip: bool, turns: i32) -> R<Plan> {
        let l = lattice::read(s.kind, graph);
        let mut r = Rng::of(s.seed.wrapping_mul(131).wrapping_add(graph as i32));
        let puzzle = Puzzle::new(s.kind, &mut r);
        let mut p = Plan::new([s.x, s.y, s.z], "realm");
        p.clear = 17.;
        let f = &self.w.facts;
        let mut b = Build { g: self, f, s: s.clone(), p, vol: Vol::new([0, 4, 0], [0, 4, 0]), r, m: stuff(s.kind), kind: s.kind, turns, halls: vec![], ties: vec![], doors: vec![], acts: vec![], cells: vec![], marks: [None; 4], keep: vec![], puzzle, set: HashSet::new() };
        b.lay_out(&l, flip)?;
        b.carve()?;
        b.line();
        b.fixtures()?;
        b.furnish();
        let exit = b.surface();
        let people = b.people();
        let Build { mut p, mut vol, halls, ties, doors, acts, mut cells, marks, puzzle, mut r, f, .. } = b;
        for c in &mut cells {
            c.1 = match c.1 {
                Show::If(w, a, b) => Show::If(w, voxel(f, a), voxel(f, b)),
                Show::Arm(h, x, y, b, a, d) => Show::Arm(h, x, y, b, voxel(f, a), voxel(f, d)),
            };
        }
        let find = |n: &str| halls.iter().position(|h| h.name == n);
        let solved = puzzle::solve(&puzzle, &Graph { rooms: halls.len(), ties: &ties, acts: &acts, entry: 0, goal: find(cast(s.kind)[0]).ok_or("no goal")?, exit: find("out") })?;
        let rooms = halls.iter().enumerate().filter(|(_, h)| !h.well).map(|(i, h)| Room { i: i as i32, j: 0, x: h.x, z: h.z, y: h.y, hx: h.hx, hz: h.hz, h: h.h, use_: if h.name == cast(s.kind)[0] { Use::Vault } else { Use::Hall }, doors: [0; 4] }).collect();
        let told = [r.n(NAMES), r.n(3), 60 + r.n(700), r.n(8)];
        let v = Vault { dungeon: Dungeon { site: s.clone(), told, marks, rooms, dwellers: people, locks: vec![] }, puzzle, halls, ties, doors, acts, cells, graph, exit, way: solved.way, states: solved.states };
        for c in v.show(&v.puzzle.start()) {
            vol.set(f, c.at[0], c.at[1], c.at[2], c.v);
        }
        p.grow(vol.x0, vol.z0);
        p.grow(vol.x0 + vol.w - 1, vol.z0 + vol.d - 1);
        p.vol = Some(vol);
        p.about = About::Vault(Box::new(v));
        Ok(p)
    }
}
impl Build<'_, '_> {
    fn hall(&self, name: &str) -> R<usize> {
        self.halls.iter().position(|h| h.name == name).ok_or_else(|| format!("no {name}"))
    }
    fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        self.vol.get(x, y, z)
    }
    fn put(&mut self, x: i32, y: i32, z: i32, v: i32) {
        let v = voxel(self.f, v);
        self.vol.set(self.f, x, y, z, v);
    }
    fn wall_at(&mut self, x: i32, y: i32, z: i32, v: i32) {
        self.put(x, y, z, v);
        self.set.insert([x, y, z]);
    }

    /// Where every room lies in the world, and how deep.
    fn lay_out(&mut self, l: &Lattice, flip: bool) -> R<()> {
        let (t, s) = (self.turns, self.s.clone());
        let m = if flip { -1 } else { 1 };
        let side = |q: i32| {
            let [a, b] = SIDE[q as usize];
            let (a, b) = spin(a * m, b, t);
            SIDE.iter().position(|d| *d == [a, b]).unwrap() as i32
        };
        self.ties = l.ties.iter().map(|t| (t.a, t.b, t.gate)).collect();
        let by_well = |i: usize| l.ties.iter().any(|t| t.a == i && l.boxes[t.b].well || t.b == i && l.boxes[t.a].well);
        let mut sinks = vec![];
        let mut top = 1e9f64;
        for (i, b) in l.boxes.iter().enumerate() {
            let (x, z) = spin(b.x * m, b.z, t);
            let (hx, hz) = if t & 1 == 0 { (b.hx, b.hz) } else { (b.hz, b.hx) };
            let flat = by_well(i) || self.kind == D::Refuge || matches!(b.name, "garden" | "cloister" | "east_floor" | "west_floor" | "accounting_hall");
            let sink = if flat || b.well { 0 } else { self.r.n(3) };
            sinks.push(sink);
            self.halls.push(Hall { name: b.name, x: s.x + x, z: s.z + z, y: 0, up: 0, hx, hz, h: b.h, well: b.well, ends: b.ends.map(side), doors: vec![], rests: vec![] });
            if !b.well {
                let h = self.halls[i].clone();
                for q in 0..9 {
                    let (x, z) = (h.x + (q % 3 - 1) * (h.hx + 2), h.z + (q / 3 - 1) * (h.hz + 2));
                    let y = self.g.column(x as f64 + 0.5, z as f64 + 0.5).h;
                    top = top.min(y - 5. - b.h as f64 + (b.deck * l.drop + sink) as f64);
                }
            }
        }
        let y0 = (top as i32).min(s.y + 1 - 10);
        if s.y + 1 - y0 > 40 {
            return Err(format!("{} below the way in", s.y + 1 - y0));
        }
        for (i, b) in l.boxes.iter().enumerate() {
            let (x, z) = (self.halls[i].x as f64 + 0.5, self.halls[i].z as f64 + 0.5);
            let up = if !b.well { 0 } else if b.deck >= 0 { y0 - b.deck * l.drop } else if b.name == "in" { s.y + 1 } else { self.g.ground_y(x, z) + 1 };
            let h = &mut self.halls[i];
            h.y = y0 - b.to * l.drop - sinks[i];
            h.up = up;
            if h.well {
                // how long the flights are
                let (t, two) = (h.up - h.y, h.ends[0] == h.ends[1]);
                let k = (if two { 2 } else { 1 }..).step_by(2).find(|k| (t + k - 1) / k <= 8).unwrap();
                let n = (t + k - 1) / k;
                if t < 4 {
                    return Err("a well without depth".into());
                }
                h.h = n;
                let half = (n + 4) / 2;
                (h.hx, h.hz) = if h.ends[0] < 2 { (half, 2) } else { (2, half) };
            }
        }
        // no room may touch another
        let span = |h: &Hall| {
            let low = if h.name.ends_with("_floor") && self.kind == D::Mint { h.y - PIT } else { h.y };
            [h.x - h.hx, h.x + h.hx, h.z - h.hz, h.z + h.hz, low, if h.well { h.up + 3 } else { h.y + h.h - 1 }]
        };
        let (mut lo, mut hi) = ([i32::MAX; 3], [i32::MIN; 3]);
        for (i, a) in self.halls.iter().enumerate() {
            let p = span(a);
            lo = [lo[0].min(p[0] - 3), lo[1].min(p[4] - 4), lo[2].min(p[2] - 3)];
            hi = [hi[0].max(p[1] + 3), hi[1].max(p[5] + 3), hi[2].max(p[3] + 3)];
            for b in &self.halls[..i] {
                let q = span(b);
                let inner = |x: &Hall, y: &Hall| x.name == "garden" && (y.name == "cloister" || y.name == "cellar") || x.name == "cellar" && y.name == "cloister";
                if !inner(a, b) && !inner(b, a) && (0..3).all(|k| p[2 * k] <= q[2 * k + 1] + 1 && q[2 * k] <= p[2 * k + 1] + 1) {
                    return Err(format!("{} runs into {}", a.name, b.name));
                }
            }
        }
        if lo[1] < 6 {
            return Err("too deep".into());
        }
        self.vol = Vol::new(lo, hi);
        Ok(())
    }

    fn open_box(&mut self, h: &Hall, y: i32) {
        let garden = h.name == "garden";
        let cove = h.h >= 6 && !h.name.ends_with("_floor") && !garden;
        for z in -h.hz..=h.hz {
            for x in -h.hx..=h.hx {
                let edge = x.abs() == h.hx || z.abs() == h.hz;
                for q in 0..h.h {
                    if !(cove && edge && q == h.h - 1) {
                        self.put(h.x + x, y + q, h.z + z, AIR);
                    }
                }
                let v = if garden {
                    MOSS
                } else if edge || (x + z) % 4 != 0 || (x - z) % 4 != 0 {
                    self.m.floor[0]
                } else {
                    self.m.floor[1]
                };
                self.put(h.x + x, y - 1, h.z + z, v);
            }
        }
    }
    fn carve(&mut self) -> R<()> {
        for i in 0..self.halls.len() {
            let h = self.halls[i].clone();
            if h.well {
                continue;
            }
            if self.kind == D::Mint && h.name.ends_with("_floor") {
                self.pit(&h);
            } else {
                self.open_box(&h, h.y);
            }
        }
        if let Ok(c) = self.hall("cloister") {
            // the garden behind its walls, with windows to look through
            let g = self.halls[self.hall("garden")?].clone();
            let _ = c;
            for z in -g.hz - 1..=g.hz + 1 {
                for x in -g.hx - 1..=g.hx + 1 {
                    let e = (x.abs() == g.hx + 1, z.abs() == g.hz + 1);
                    if !e.0 && !e.1 {
                        continue;
                    }
                    let along = if e.0 { z } else { x };
                    let post = e.0 && e.1 || along.rem_euclid(4) == 2;
                    for y in -1..g.h {
                        let v = if post || y < 1 || y > 3 { self.m.wall[1] } else { LEAF_GLASS };
                        self.wall_at(g.x + x, g.y + y, g.z + z, v);
                    }
                }
            }
        }
        for i in 0..self.halls.len() {
            if self.halls[i].well {
                self.well(i);
            }
        }
        let mut done: Vec<(usize, Vec<Pace>)> = vec![];
        for (k, &(a, b, gate)) in self.ties.clone().iter().enumerate() {
            let inside = |n: &str| self.halls[a].name == n || self.halls[b].name == n;
            if inside("garden") && inside("cellar") {
                // the stairs begin in the garden itself
                let h = &self.halls[self.hall("cellar")?];
                let [dx, dz] = SIDE[h.ends[0] as usize];
                let p = [h.x + dx * (h.h + 4) / 2, h.up, h.z + dz * (h.h + 4) / 2];
                self.doors.push([p, p]);
                continue;
            }
            let way = if inside("garden") && inside("cloister") { self.garden_gate(a, b) } else { self.route(a, b, &done)? };
            let mid = (way.len() / 2..way.len()).chain((0..way.len() / 2).rev()).find(|&i| way[i].step.is_none() && [i.wrapping_sub(1), i + 1].iter().all(|&j| way.get(j).is_none_or(|q| q.dir == way[i].dir && q.step.is_none())));
            for (i, q) in way.iter().enumerate() {
                let turn = way.get(i + 1).is_some_and(|n| n.dir != q.dir) || i > 0 && way[i - 1].dir != q.dir;
                let d = SIDE[q.dir];
                for s in -1..=1i32 {
                    for e in if turn { -1..=1 } else { 0..=0i32 } {
                        let (x, z) = (q.x + d[1].abs() * s + d[0].abs() * e, q.z + d[0].abs() * s + d[1].abs() * e);
                        self.put(x, q.y - 1, z, self.m.way);
                        self.put(x, q.y, z, if let Some(r) = q.step { self.f.sh(self.m.way, S_STAIR + r as i32) } else { AIR });
                        for y in 1..if q.step.is_some() { 4 } else { 3 } {
                            self.put(x, q.y + y, z, AIR);
                        }
                    }
                }
            }
            if gate != 0 {
                let q = way[mid.ok_or_else(|| format!("no room for the gate {} {}", self.halls[a].name, self.halls[b].name))?];
                let d = SIDE[q.dir];
                for s in -1..=1 {
                    for y in 0..3 {
                        self.cells.push(([q.x + d[1].abs() * s, q.y + y, q.z + d[0].abs() * s], Show::If(When::Gate(gate), AIR, at(prop::BARS, if d[0] != 0 { 1 } else { 3 }, 0))));
                    }
                }
            } else if way.len() > 5 && let Some(m) = mid {
                let q = way[m];
                let d = SIDE[q.dir];
                // a light in the wall
                self.wall_at(q.x + 2 * d[1].abs(), q.y + 1, q.z + 2 * d[0].abs(), LAMP);
            }
            let ends = [(a, way[0], way[0].dir), (b, way[way.len() - 1], way[way.len() - 1].dir ^ 1)];
            self.doors.push([0, 1].map(|k| {
                let (_, q, side) = ends[k];
                [q.x - SIDE[side][0], q.y, q.z - SIDE[side][1]]
            }));
            for (i, q, side) in ends {
                let h = &mut self.halls[i];
                h.doors.push((side as i32, if side < 2 { q.z - h.z } else { q.x - h.x }));
                let [dx, dz] = SIDE[side];
                self.keep.push((i, [q.x - dx, q.y, q.z - dz]));
            }
            done.push((k, way));
        }
        Ok(())
    }
    /// From the walk of the cloister through the wall into the garden.
    fn garden_gate(&mut self, a: usize, b: usize) -> Vec<Pace> {
        let g = &self.halls[if self.halls[a].name == "garden" { a } else { b }];
        // on the side of the way in
        let (dx, dz) = spin(0, 1, self.turns);
        let dir = SIDE.iter().position(|d| *d == [dx, dz]).unwrap();
        vec![Pace { x: g.x - dx * (g.hx + 1), z: g.z - dz * (g.hz + 1), dir, y: g.y, step: None }]
    }
    /// A work floor: a ledge at the height of the hall, and below it a floor that may stand under water, with stairs along one wall.
    fn pit(&mut self, h: &Hall) {
        let hall = self.halls[self.hall("accounting_hall").unwrap()].clone();
        let (dx, dz) = ((hall.x - h.x).signum(), (hall.z - h.z).signum());
        // the hall lies off along one axis only
        let (dx, dz) = if (hall.x - h.x).abs() > (hall.z - h.z).abs() { (dx, 0) } else { (0, dz) };
        let half = if dx != 0 { h.hx } else { h.hz };
        self.open_box(h, h.y);
        for z in -h.hz..=h.hz {
            for x in -h.hx..=h.hx {
                // away from the ledge
                let u = half - (x * dx + z * dz);
                let w = if dx != 0 { z } else { x };
                let (px, pz) = (h.x + x, h.z + z);
                if u < 3 {
                    continue;
                }
                let k = u - 3;
                // two wide, along the wall
                let wide = if dx != 0 { h.hz } else { h.hx };
                let stair = w >= wide - 1 && k < PIT;
                for y in 0..=PIT {
                    self.put(px, h.y - y, pz, if y < PIT { AIR } else { self.m.floor[0] });
                }
                self.put(px, h.y - PIT - 1, pz, self.m.floor[0]);
                if stair {
                    let up = SIDE.iter().position(|d| *d == [dx, dz]).unwrap() as i32;
                    for y in k + 1..=PIT {
                        self.put(px, h.y - y, pz, if y == k + 1 { self.f.sh(self.m.way, S_STAIR + up) } else { self.m.wall[1] });
                    }
                } else {
                    // the water of the sluice; solid things that stand there are left out of it later
                    for y in 0..DEEP {
                        self.cells.push(([px, h.y - PIT + y, pz], Show::If(When::Wet(h.name == "east_floor"), WATER, AIR)));
                    }
                }
                if u == 3 && !(w >= wide - 1) {
                    self.put(px - dx * -1, h.y, pz - dz * -1, at(prop::RAILING, SIDE.iter().position(|d| *d == [-dx, -dz]).unwrap() as i32, 0));
                }
            }
        }
        // windows from the hall
        let gap = if dx != 0 { (hall.x - h.x).abs() - hall.hx - h.hx - 1 } else { (hall.z - h.z).abs() - hall.hz - h.hz - 1 };
        for w in [-5, -4, 4, 5] {
            for u in 1..=gap {
                for y in 1..4 {
                    let (x, z) = if dx != 0 { (h.x + dx * (half + u), h.z + w) } else { (h.x + w, h.z + dz * (half + u)) };
                    self.wall_at(x, h.y + y, z, if u == 1 { CLEAR_GLASS } else { AIR });
                }
            }
        }
    }
    /// Stairs that turn at landings, two wide, down from one level to another.
    fn well(&mut self, i: usize) {
        let h = self.halls[i].clone();
        let n = h.h;
        let len = n + 4;
        let [ax, az] = SIDE[h.ends[0] as usize];
        let start = len / 2;
        // t runs away from the upper landing, s across
        let cell = |t: i32, s: i32| (h.x + ax * (start - t) + az.abs() * s, h.z + az * (start - t) + ax.abs() * s);
        let (mut y, mut flight) = (h.up, 0);
        let floor = self.m.way;
        let back = (h.ends[0] ^ 1) as usize;
        let landing = |b: &mut Self, y: i32, far: bool| {
            for t in if far { len - 2..len } else { 0..2 } {
                for s in -2..=2 {
                    let (x, z) = cell(t, s);
                    b.put(x, y - 1, z, floor);
                    for q in 0..3 {
                        b.put(x, y + q, z, AIR);
                    }
                }
            }
        };
        landing(self, y, false);
        while y > h.y {
            let steps = n.min(y - h.y);
            let lane = if flight % 2 == 0 { [-2, -1] } else { [1, 2] };
            for j in 0..n {
                let t = if flight % 2 == 0 { 2 + j } else { len - 3 - j };
                for s in lane {
                    let (x, z) = cell(t, s);
                    let down = (j + 1).min(steps);
                    let rises = if flight % 2 == 0 { h.ends[0] as usize } else { back };
                    if j < steps {
                        self.put(x, y - down, z, self.f.sh(floor, S_STAIR + rises as i32));
                        self.put(x, y - down - 1, z, floor);
                        for q in 1..=4 {
                            if y - down + q < h.up + 3 {
                                self.put(x, y - down + q, z, AIR);
                            }
                        }
                    } else {
                        self.put(x, y - down - 1, z, floor);
                        for q in 0..3 {
                            self.put(x, y - down + q, z, AIR);
                        }
                    }
                }
            }
            y -= steps;
            flight += 1;
            landing(self, y, flight % 2 == 1);
            let (x, z) = cell(if flight % 2 == 1 { len - 1 } else { 0 }, 0);
            self.halls[i].rests.push([x, y, z]);
            let [bx, bz] = SIDE[if flight % 2 == 1 { back } else { h.ends[0] as usize }];
            if y > h.y {
                self.wall_at(x + bx, y + 1, z + bz, LAMP);
            }
        }
    }
    /// The places of a hall a corridor can leave from: side, and from where to where along it.
    fn ports(&self, i: usize, level: usize) -> Vec<(usize, i32, i32)> {
        let h = &self.halls[i];
        if !h.well {
            return (0..4)
                .filter(|&s| {
                    // from a work floor only the ledge leads out
                    if self.kind == D::Mint && h.name.ends_with("_floor") {
                        let a = &self.halls[self.hall("accounting_hall").unwrap()];
                        SIDE[s] == [(a.x - h.x).signum() * i32::from((a.x - h.x).abs() > (a.z - h.z).abs()), (a.z - h.z).signum() * i32::from((a.x - h.x).abs() < (a.z - h.z).abs())]
                    } else {
                        true
                    }
                })
                .map(|s| if s < 2 { (s, h.z - h.hz + 1, h.z + h.hz - 1) } else { (s, h.x - h.hx + 1, h.x + h.hx - 1) })
                .collect();
        }
        let e = h.ends[level] as usize;
        let mut o = vec![if e < 2 { (e, h.z - 1, h.z + 1) } else { (e, h.x - 1, h.x + 1) }];
        // a landing is two deep, a way three wide: it takes the first step of the flight along, which lies above it
        let half = (h.h + 4) / 2;
        let len = h.h + 4;
        let [ax, az] = SIDE[h.ends[0] as usize];
        let t = if e == h.ends[0] as usize { 0 } else { len - 1 };
        let (x, z) = (h.x + ax * (half - t), h.z + az * (half - t));
        for s in 0..4 {
            if s >> 1 != e >> 1 {
                let c = if s < 2 { z } else { x };
                o.push((s, c, c));
            }
        }
        o
    }
    /// Do two ways leave the same landing? Then they may run into each other, as long as neither has a gate.
    fn meets(&self, k: usize, a: usize, b: usize) -> bool {
        let t = self.ties[k];
        let own = self.ties.iter().find(|t| t.0 == a && t.1 == b).unwrap();
        t.2 == 0 && own.2 == 0 && [t.0, t.1].iter().any(|&i| (i == a || i == b) && self.halls[i].well)
    }
    fn route(&self, a: usize, b: usize, done: &[(usize, Vec<Pace>)]) -> R<Vec<Pace>> {
        let level = |i: usize, o: usize| {
            let (h, o) = (&self.halls[i], &self.halls[o]);
            // the end of a well that is closer to the other room
            let q = if o.well { o.up } else { o.y };
            if h.well && (h.up - q).abs() < (h.y - q).abs() { 0 } else { 1 }
        };
        let (la, lb) = (level(a, b), level(b, a));
        let y = |i: usize, l: usize| if self.halls[i].well && l == 0 { self.halls[i].up } else { self.halls[i].y };
        let (ya, yb) = (y(a, la), y(b, lb));
        let mut best: Option<(usize, Vec<Pace>)> = None;
        let mut why = String::from("no sides fit");
        for (sa, a0, a1) in self.ports(a, la) {
            for (sb, b0, b1) in self.ports(b, lb) {
                let (ha, hb) = (&self.halls[a], &self.halls[b]);
                // cells right outside
                let edge = |h: &Hall, s: usize| h.x * SIDE[s][0].abs() + h.z * SIDE[s][1].abs() + (SIDE[s][0] + SIDE[s][1]) * (if s < 2 { h.hx } else { h.hz } + 1);
                // a well is an even number of blocks long, and one shorter on the far side
                let edge = |h: &Hall, s: usize| edge(h, s) - i32::from(h.well && h.h % 2 == 0 && s as i32 == h.ends[0] ^ 1) * (SIDE[s][0] + SIDE[s][1]);
                let (ea, eb) = (edge(ha, sa), edge(hb, sb));
                let point = |s: usize, e: i32, c: i32| if s < 2 { [e, c] } else { [c, e] };
                let mid = |lo: i32, hi: i32| (lo + hi).div_euclid(2);
                let mut corners: Vec<[i32; 2]>;
                if sa ^ 1 == sb {
                    let sign = SIDE[sa][0] + SIDE[sa][1];
                    if (eb - ea) * sign < 0 {
                        continue;
                    }
                    let (lo, hi) = (a0.max(b0), a1.min(b1));
                    if lo <= hi {
                        let c = mid(lo, hi);
                        corners = vec![point(sa, ea, c), point(sa, eb, c)];
                    } else {
                        let (ca, cb) = (mid(a0, a1).clamp(b0.min(a1).max(a0), b1.max(a0).min(a1)), mid(b0, b1).clamp(a0.min(b1).max(b0), a1.max(b0).min(b1)));
                        let m = mid(ea, eb);
                        corners = vec![point(sa, ea, ca), point(sa, m, ca), point(sa, m, cb), point(sa, eb, cb)];
                    }
                } else if sa >> 1 != sb >> 1 {
                    let (ca, cb) = (mid(a0, a1), mid(b0, b1));
                    let turn = if sa < 2 { [cb, ca] } else { [ca, cb] };
                    corners = vec![point(sa, ea, ca), turn, point(sb, eb, cb)];
                    let d = SIDE[sa];
                    let e = SIDE[sb];
                    let (p, q) = (corners[0], corners[2]);
                    if (turn[0] - p[0]) * d[0] + (turn[1] - p[1]) * d[1] < 1 || (turn[0] - q[0]) * e[0] + (turn[1] - q[1]) * e[1] < 1 {
                        continue;
                    }
                } else {
                    continue;
                }
                corners.dedup();
                let mut way = vec![Pace { x: corners[0][0], z: corners[0][1], dir: sa, y: ya, step: None }];
                for w in corners.windows(2) {
                    let d = [(w[1][0] - w[0][0]).signum(), (w[1][1] - w[0][1]).signum()];
                    let dir = SIDE.iter().position(|q| *q == d).unwrap();
                    for k in 1..=(w[1][0] - w[0][0]).abs() + (w[1][1] - w[0][1]).abs() {
                        way.push(Pace { x: w[0][0] + d[0] * k, z: w[0][1] + d[1] * k, dir, y: ya, step: None });
                    }
                }
                let n = way.len();
                if way[n - 1].dir != sb ^ 1 {
                    why = "arrives sideways".into();
                    continue;
                }
                // steps on a straight piece
                let drop = (ya - yb).unsigned_abs() as usize;
                if drop > 0 {
                    let straight = |i: usize| i > 0 && i + 1 < n && way[i - 1].dir == way[i].dir && way[i + 1].dir == way[i].dir && way.get(i + 2).is_none_or(|q| q.dir == way[i].dir) && (i < 2 || way[i - 2].dir == way[i].dir);
                    let Some(from) = (1..n).find(|&i| (i..i + drop).all(straight)) else {
                        why = format!("no room for {drop} steps on {n}");
                        continue;
                    };
                    let down = yb < ya;
                    let mut y = ya;
                    for (i, q) in way.iter_mut().enumerate() {
                        if (from..from + drop).contains(&i) {
                            if down {
                                y -= 1;
                            }
                            (q.y, q.step) = (y, Some(if down { q.dir ^ 1 } else { q.dir }));
                            if !down {
                                y += 1;
                            }
                        } else {
                            q.y = y;
                        }
                    }
                }
                // nothing else in the way
                let hit = self.halls.iter().enumerate().find(|(i, h)| {
                    let (lo, hi) = (if h.name.ends_with("_floor") && self.kind == D::Mint { h.y - PIT } else { h.y }, if h.well { h.up + 2 } else { h.y + h.h - 1 });
                    let own = *i == a || *i == b;
                    way.iter().enumerate().any(|(k, q)| {
                        let r = if own { 1 } else { 2 };
                        let along = SIDE[q.dir];
                        // the first and the last cell touch their own room
                        let (rx, rz) = if own { (r * i32::from(along[1] != 0 || k > 0 && k + 1 < n), r * i32::from(along[0] != 0 || k > 0 && k + 1 < n)) } else { (r, r) };
                        (q.x - h.x).abs() <= h.hx + rx - i32::from(own && k > 0 && k + 1 < n && n > 2 && (rx + rz > 1)) && (q.z - h.z).abs() <= h.hz + rz - i32::from(own && k > 0 && k + 1 < n && n > 2 && (rx + rz > 1)) && q.y - 1 <= hi && q.y + 4 >= lo && !(own && k == 0) && !(own && k + 1 == n)
                    })
                });
                if let Some((_, h)) = hit {
                    why = format!("runs into {}", h.name);
                    continue;
                }
                if let Some((k, _)) = done.iter().find(|(k, o)| !self.meets(*k, a, b) && o.iter().any(|p| way.iter().any(|q| (p.x - q.x).abs() < 4 && (p.z - q.z).abs() < 4 && (p.y - q.y).abs() < 6))) {
                    let t = self.ties[*k];
                    why = format!("runs into the way from {} to {}", self.halls[t.0].name, self.halls[t.1].name);
                    continue;
                }
                let cost = n + if way.iter().any(|q| q.dir != way[0].dir) { 6 } else { 0 };
                if best.as_ref().is_none_or(|q| cost < q.0) {
                    best = Some((cost, way));
                }
            }
        }
        best.map(|q| q.1).ok_or_else(|| format!("no way from {} to {}: {why}", self.halls[a].name, self.halls[b].name))
    }
    /// Walls, floors and ceilings around everything that is open.
    fn line(&mut self) {
        let (w, h, d) = (self.vol.w, self.vol.h, self.vol.d);
        let (x0, y0, z0) = (self.vol.x0, self.vol.y0, self.vol.z0);
        // where it opens to the land above, the buildings there take over
        let tops: Vec<(i32, i32, i32, i32, i32)> = self.halls.iter().filter(|h| h.name == "in" || h.name == "out").map(|h| (h.x, h.z, h.hx + 2, h.hz + 2, h.up)).collect();
        let mut todo = vec![];
        for z in z0..z0 + d {
            for x in x0..x0 + w {
                let lid = tops.iter().find(|t| (x - t.0).abs() <= t.2 && (z - t.1).abs() <= t.3).map_or(i32::MAX, |t| t.4);
                for y in y0..y0 + h {
                    let v = self.get(x, y, z);
                    if v != NONE || y >= lid {
                        continue;
                    }
                    let open = |a: i32, b: i32, c: i32| {
                        let v = self.get(x + a, y + b, z + c);
                        v != NONE && (v == AIR || (S_STAIR..S_PILLAR).contains(&self.f.shape(v)))
                    };
                    if !(-1..=1).any(|a| (-1..=1).any(|b| (-1..=1).any(|c| open(a, b, c)))) {
                        continue;
                    }
                    let side = open(-1, 0, 0) || open(1, 0, 0) || open(0, 0, -1) || open(0, 0, 1);
                    let v = if open(0, 1, 0) && !side {
                        self.m.floor[0]
                    } else if open(0, -1, 0) && !side {
                        if (x + z) % 5 == 0 { self.m.trim } else { self.m.ceiling }
                    } else {
                        let k = (x.wrapping_mul(7) ^ y.wrapping_mul(13) ^ z.wrapping_mul(29)).rem_euclid(11);
                        self.m.wall[if k == 0 { 2 } else if k < 4 { 1 } else { 0 }]
                    };
                    todo.push((x, y, z, v));
                }
            }
        }
        for (x, y, z, v) in todo {
            self.put(x, y, z, v);
        }
        // a band around every room
        for i in 0..self.halls.len() {
            let q = self.halls[i].clone();
            if q.well || q.name == "garden" {
                continue;
            }
            for y in [q.y, q.y + 4] {
                for z in -q.hz - 1..=q.hz + 1 {
                    for x in -q.hx - 1..=q.hx + 1 {
                        if (x.abs() > q.hx) != (z.abs() > q.hz) && y < q.y + q.h - 1 {
                            let p = [q.x + x, y, q.z + z];
                            let v = self.get(p[0], p[1], p[2]);
                            if v != NONE && v != AIR && self.f.shape(v) == 0 && !self.set.contains(&p) {
                                self.put(p[0], p[1], p[2], self.m.trim);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Free places along the walls, best first: the cell, the side it looks to, and how far it is along the wall.
    fn spots(&self, i: usize) -> Vec<([i32; 3], usize, i32)> {
        let h = &self.halls[i];
        let mut o = vec![];
        for s in 0..4usize {
            let half = if s < 2 { h.hz } else { h.hx };
            for c in 1 - half..half {
                let door = h.doors.iter().filter(|d| d.0 == s as i32).map(|d| (d.1 - c).abs()).min().unwrap_or(99);
                if door < 3 {
                    continue;
                }
                let [dx, dz] = SIDE[s];
                let p = [h.x + dx * h.hx + dz.abs() * c, h.y, h.z + dz * h.hz + dx.abs() * c];
                let wall = |y: i32| {
                    let v = self.get(p[0] + dx, p[1] + y, p[2] + dz);
                    v != NONE && self.f.shape(v) == 0 && self.f.full(v)
                };
                if self.get(p[0], p[1], p[2]) == AIR && self.get(p[0] - dx, p[1], p[2] - dz) == AIR && wall(0) && wall(1) && wall(2) {
                    let own = i32::from(h.doors.iter().any(|d| d.0 == s as i32));
                    o.push((own * 20 + c.abs(), (p, s ^ 1, c)));
                }
            }
        }
        o.sort_by_key(|q| q.0);
        o.into_iter().map(|q| q.1).collect()
    }
    /// Something to use at a wall of a room, at least `gap` from everything set there before.
    fn fix(&mut self, i: usize, id: i32, what: Do, gap: i32) -> R<([i32; 3], usize)> {
        let taken: Vec<[i32; 3]> = self.acts.iter().filter(|a| a.room == i).map(|a| a.at).chain(self.marks.iter().flatten().copied()).collect();
        let l = self.spots(i);
        let (p, s, _) = *l.iter().find(|q| taken.iter().all(|t| (t[0] - q.0[0]).abs() + (t[2] - q.0[2]).abs() >= gap)).ok_or_else(|| format!("no place for {what:?} in {}", self.halls[i].name))?;
        self.act(i, what, p, at(id, s as i32, 0), s);
        Ok((p, s))
    }
    fn act(&mut self, i: usize, what: Do, p: [i32; 3], v: i32, s: usize) {
        self.put(p[0], p[1], p[2], v);
        let stand = [p[0] + SIDE[s][0], p[1], p[2] + SIDE[s][1]];
        self.acts.push(Act { what, room: i, at: p, stand });
        self.keep.push((i, stand));
    }
    /// The wall behind something that looks to side s, some blocks up and along.
    fn behind(&self, p: [i32; 3], s: usize, up: i32, along: i32) -> [i32; 3] {
        let [dx, dz] = SIDE[s];
        [p[0] - dx + dz.abs() * along, p[1] + up, p[2] - dz + dx.abs() * along]
    }
    fn fixtures(&mut self) -> R<()> {
        let kind = self.puzzle.kind.clone();
        match kind {
            puzzle::Kind::Crypt { walk, relief, loft } => {
                const RELIEF: [i32; 3] = [CRYPT_RELIEF, GARGOYLE_RELIEF, TREFOIL_FRIEZE];
                const EMBLEM: [i32; 3] = [prop::HARP, prop::LECTERN, prop::LAMPPOST];
                let i = self.hall("scriptorium")?;
                // the fresco: three saints side by side, the first at the left
                let (p, s) = self.fix(i, prop::STATUE, Do::Clue(0), 2)?;
                let left = if matches!(s, 0 | 3) { -1 } else { 1 };
                for k in 0..3 {
                    let q = self.behind(p, s, 2, (k - 1) * 2 * left);
                    self.wall_at(q[0], q[1], q[2], RELIEF[relief[walk[k as usize] as usize] as usize]);
                    let q = self.behind(p, s, 3, (k - 1) * 2 * left);
                    self.wall_at(q[0], q[1], q[2], GILDED_TRIM);
                    if k != 1 {
                        let q = self.behind(p, s, 0, (k - 1) * 2 * left);
                        self.put(q[0] + SIDE[s][0], q[1], q[2] + SIDE[s][1], at(EMBLEM[walk[k as usize] as usize], s as i32, 0));
                    }
                }
                for k in 0..SAINTS.len() {
                    let i = self.hall(if k < 2 { "west_chapel" } else { "east_chapel" })?;
                    let (p, s) = self.fix(i, prop::STATUE, Do::Clue(k as u8 + 1), 3)?;
                    let q = self.behind(p, s, 2, 0);
                    self.wall_at(q[0], q[1], q[2], RELIEF[relief[k] as usize]);
                    let q = self.behind(p, s, 0, 1);
                    let c = [q[0] + SIDE[s][0], q[1], q[2] + SIDE[s][1]];
                    if self.get(c[0], c[1], c[2]) == AIR {
                        self.put(c[0], c[1], c[2], at(EMBLEM[k], s as i32, 0));
                    }
                }
                let i = self.hall("bell_loft")?;
                for k in 0..3 {
                    let (p, s) = self.fix(i, prop::BELL, Do::Bell(k), 3)?;
                    let q = self.behind(p, s, 2, 0);
                    self.wall_at(q[0], q[1], q[2], RELIEF[loft[k as usize] as usize]);
                }
                // three arches over the bars of the choir, seen from the nave
                let (nave, choir) = (self.hall("nave")?, self.hall("choir")?);
                let gate = self.cells.iter().find(|c| matches!(c.1, Show::If(When::Gate(GOAL), ..))).unwrap().0;
                let n = self.halls[nave].clone();
                let _ = choir;
                let d = self.halls[nave].doors.iter().find(|d| {
                    let p = if d.0 < 2 { [n.x + SIDE[d.0 as usize][0] * n.hx, n.z + d.1] } else { [n.x + d.1, n.z + SIDE[d.0 as usize][1] * n.hz] };
                    (p[0] - gate[0]).abs() + (p[1] - gate[2]).abs() < 10
                });
                let &(s, c) = d.ok_or("no choir door")?;
                let [dx, dz] = SIDE[s as usize];
                for k in 0..3 {
                    let o = c + (k - 1) * 2;
                    let q = [n.x + dx * (n.hx + 1) + dz.abs() * o, n.y + 5, n.z + dz * (n.hz + 1) + dx.abs() * o];
                    self.cells.push((q, Show::If(When::Rung(k as u8), LAMP, MIDNIGHT_MARBLE)));
                    self.wall_at(q[0], q[1] + 1, q[2], GILDED_TRIM);
                }
                self.fix(self.hall("return_gallery")?, prop::WHEEL, Do::Back, 2)?;
            },
            puzzle::Kind::Abbey { flip, .. } => {
                for (half, name) in ["east_wing", "west_wing"].into_iter().enumerate() {
                    let i = self.hall(name)?;
                    let h = self.halls[i].clone();
                    let m = if flip[half] { -1 } else { 1 };
                    for y in 0..3usize {
                        for x in 0..3usize {
                            let (cx, cz) = (h.x + (x as i32 - 1) * 3, h.z + (y as i32 - 1) * 3 * m);
                            for (bit, dx, dz) in [(0u8, 0, 0), (1, -1, 0), (2, 1, 0), (4, 0, -m), (8, 0, m)] {
                                let q = [cx + dx, h.y - 1, cz + dz];
                                self.put(q[0], q[1] - 1, q[2], self.m.wall[1]);
                                self.cells.push((q, Show::Arm(half, x, y, bit, POLISHED_LIMESTONE, BLACK_TUFF)));
                            }
                            for (dx, dz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                                self.put(cx + dx, h.y - 1, cz + dz, POLISHED_LIMESTONE);
                            }
                            if let Some(k) = puzzle::elbow_at(half, x, y) {
                                // the wheel stands on a corner of its tile, off the water
                                let (ox, oz) = (if x == 2 { 1 } else { -1 }, if y == 2 { m } else { -m });
                                self.act(i, Do::Turn(k as u8), [cx + ox, h.y, cz + oz], at(prop::WHEEL, 3, 0), if ox > 0 { 1 } else { 0 });
                            }
                        }
                    }
                    // the grate beside the grid
                    let (gx, gz) = if half == 0 { (h.x, h.z + 5 * m) } else { (h.x + 5, h.z + 3 * m) };
                    self.put(gx, h.y - 2, gz, self.m.wall[1]);
                    self.cells.push(([gx, h.y - 1, gz], Show::If(When::Drain(half), WATER, BRONZE_GRATE)));
                    // where it comes from, or goes on to
                    let (gx, gz) = if half == 0 { (h.x - 5, h.z - 3 * m) } else { (h.x + 5, h.z) };
                    self.put(gx, h.y - 1, gz, GILDED_TRIM);
                    let (gx, gz) = if half == 0 { (h.x - 5, h.z) } else { (h.x + 3, h.z - 5 * m) };
                    self.put(gx, h.y - 1, gz, JADE_CERAMIC);
                    self.fix(i, prop::BELL, Do::Reset, 2)?;
                }
                self.fix(self.hall("gatehouse")?, prop::LECTERN, Do::Clue(0), 2)?;
                self.fix(self.hall("seed_vault")?, prop::WHEEL, Do::Back, 2)?;
                // the root: an old trunk, with a ring of water when it drinks
                let g = self.halls[self.hall("garden")?].clone();
                let c = self.halls[self.hall("cellar")?].clone();
                let (x, z) = (g.x + (g.x - c.x).signum() * 3, g.z + (g.z - c.z).signum() * 3);
                for y in 0..g.h {
                    self.put(x, g.y + y, z, LUMINOUS_ROOT_BARK);
                }
                for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                    self.put(x + dx, g.y - 2, z + dz, DIRT);
                    self.cells.push(([x + dx, g.y - 1, z + dz], Show::If(When::Root, WATER, TANGLED_ROOTS)));
                    self.put(x + dx * 2, g.y + g.h - 1, z + dz * 2, TANGLED_ROOTS);
                }
                for _ in 0..40 {
                    let (dx, dz) = (self.r.n(13) - 6, self.r.n(13) - 6);
                    let q = [g.x + dx, g.y, g.z + dz];
                    if self.get(q[0], q[1], q[2]) == AIR && self.get(q[0], q[1] - 1, q[2]) == MOSS && (dx.abs() < 6 && dz.abs() < 6) && !self.keep.iter().any(|k| (k.1[0] - q[0]).abs() + (k.1[2] - q[2]).abs() < 3) {
                        let v = [FERN, GLOWCAP, MOONBLOOM, FERN, FL_WHITE][self.r.n(5) as usize];
                        self.put(q[0], q[1], q[2], v);
                    }
                }
            },
            puzzle::Kind::Mint => {
                self.fix(self.hall("accounting_hall")?, prop::WHEEL, Do::Sluice, 2)?;
                let gate = self.ties.iter().find(|t| t.2 == GOAL).unwrap().0;
                self.fix(self.hall("sluice_works")?, prop::WHEEL, Do::Sluice, 2)?;
                self.fix(gate, prop::ALTAR, Do::Slot, 3)?;
                self.fix(self.hall("clerks_office")?, prop::LECTERN, Do::Clue(0), 2)?;
                self.fix(self.hall("guard_room")?, prop::CHAIN, Do::Weight, 2)?;
                self.fix(self.hall("return_gallery")?, prop::WHEEL, Do::Back, 2)?;
                let a = self.halls[self.hall("accounting_hall")?].clone();
                for (name, what, id) in [("east_floor", Do::Die, prop::ALTAR), ("west_floor", Do::Press, prop::ANVIL)] {
                    let i = self.hall(name)?;
                    let h = self.halls[i].clone();
                    let (dx, dz) = if (a.x - h.x).abs() > (a.z - h.z).abs() { ((a.x - h.x).signum(), 0) } else { (0, (a.z - h.z).signum()) };
                    let to = SIDE.iter().position(|d| *d == [dx, dz]).unwrap();
                    // in the middle of the deep floor
                    let p = [h.x - dx * 3, h.y - PIT, h.z - dz * 3];
                    self.cells.retain(|c| c.0 != p);
                    self.act(i, what, p, at(id, to as i32, 0), to);
                    // the lever stands on the ledge, at the end away from the stairs
                    let half = if dx != 0 { h.hx } else { h.hz };
                    let wide = if dx != 0 { h.hz } else { h.hx };
                    let p = [h.x + dx * half - dz.abs() * wide, h.y, h.z + dz * half - dx.abs() * wide];
                    self.act(i, Do::Sluice, p, at(prop::WHEEL, to as i32 ^ 1, 0), to ^ 1);
                    // dead machines on the floor
                    for (u, w, id) in [(0, -4, prop::GRINDSTONE), (6, -4, prop::ANVIL), (6, 1, prop::GRINDSTONE), (0, 1, prop::BARREL), (2, -6, prop::CRATE)] {
                        let p = [h.x - dx * u + dz.abs() * w, h.y - PIT, h.z - dz * u + dx.abs() * w];
                        if self.get(p[0], p[1], p[2]) == AIR && self.f.full(self.get(p[0], p[1] - 1, p[2])) {
                            self.cells.retain(|c| c.0 != p);
                            self.put(p[0], p[1], p[2], at(id, to as i32, 0));
                        }
                    }
                }
            },
            puzzle::Kind::Refuge => {
                let i = self.hall("shelter_control")?;
                for (what, id) in [(Do::Archive, prop::WHEEL), (Do::Pumps, prop::WHEEL), (Do::Vault, prop::WHEEL), (Do::Actuator, prop::LECTERN), (Do::Clue(0), prop::MAPTABLE)] {
                    let (p, s) = self.fix(i, id, what, 2)?;
                    let q = self.behind(p, s, 2, 0);
                    match what {
                        Do::Archive => self.cells.push((q, Show::If(When::Flag(2), LAMP, SERVICE_PANEL))),
                        Do::Pumps => self.cells.push((q, Show::If(When::Flag(3), LAMP, SERVICE_PANEL))),
                        Do::Vault => self.cells.push((q, Show::If(When::Flag(4), LAMP, SERVICE_PANEL))),
                        // authorization to the left, drainage to the right
                        Do::Actuator => {
                            self.cells.push((q, Show::If(When::Flag(5), LAMP, HAZARD_PLATING)));
                            self.cells.push(([q[0], q[1] - 1, q[2]], Show::If(When::Flag(6), LAMP, HAZARD_PLATING)));
                        },
                        _ => {
                            self.cells.push((q, Show::If(When::Load(1), LAMP, BR_SLATE)));
                            self.cells.push(([q[0], q[1] - 1, q[2]], Show::If(When::Load(0), LAMP, BR_SLATE)));
                        },
                    }
                }
                self.fix(self.hall("records")?, prop::LECTERN, Do::Reader, 2)?;
                let i = self.hall("pump_room")?;
                self.fix(i, prop::WHEEL, Do::Pump, 2)?;
                let h = self.halls[i].clone();
                for z in -1..=1 {
                    for x in -1..=1 {
                        self.put(h.x + x, h.y - 2, h.z + z, self.m.wall[0]);
                        self.cells.push(([h.x + x, h.y - 1, h.z + z], Show::If(When::Flag(6), BRONZE_GRATE, WATER)));
                    }
                }
                // from the gallery one looks down into the vault
                let g = self.halls[self.hall("observation_gallery")?].clone();
                for z in -1..=1 {
                    for x in -2..=2 {
                        self.wall_at(g.x + x, g.y - 1, g.z + z, CLEAR_GLASS);
                    }
                }
            },
            puzzle::Kind::Ember { want } => {
                for (k, name) in ["second_feed", "third_feed", "fourth_feed"].into_iter().enumerate() {
                    let (p, s) = self.fix(self.hall(name)?, prop::WHEEL, Do::Feed(k as u8), 2)?;
                    // as many gold bricks as it is worth
                    for j in 0..puzzle::RATE[k] as i32 {
                        let q = self.behind(p, s, 2 + j / 2, j % 2);
                        self.wall_at(q[0], q[1], q[2], M_GOLD);
                    }
                    let q = self.behind(p, s, 1, 0);
                    self.cells.push((q, Show::If(When::Flag(2 + k), LAMP, RIVETED_STEEL)));
                }
                let (p, s) = self.fix(self.hall("bypass")?, prop::WHEEL, Do::Bypass, 2)?;
                let q = self.behind(p, s, 1, 0);
                self.cells.push((q, Show::If(When::Flag(5), HAZARD_PLATING, RIVETED_STEEL)));
                let i = self.hall("valve_school")?;
                for k in 0..2 {
                    let (p, s) = self.fix(i, prop::WHEEL, Do::Try(k), 3)?;
                    if k == 0 {
                        for j in 0..3 {
                            let q = self.behind(p, s, 2, j - 1);
                            self.cells.push((q, Show::If(When::Small(j as u8), LAMP, BR_SLATE)));
                        }
                    }
                }
                let i = self.hall("gauge_hall")?;
                let (p, s) = self.fix(i, prop::LECTERN, Do::Clue(0), 2)?;
                for j in 0..9 {
                    let q = self.behind(p, s, 2, j - 4);
                    self.cells.push((q, Show::If(When::Pressure(j as u8), LAMP, BR_SLATE)));
                    let q = self.behind(p, s, 3, j - 4);
                    self.wall_at(q[0], q[1], q[2], if j + 1 == want as i32 { M_GOLD } else { RIVETED_STEEL });
                }
                self.fix(i, prop::WHEEL, Do::Release, 3)?;
                self.fix(i, prop::CHAIN, Do::Vent, 3)?;
                // slag across the foundry, which cools when the steam comes
                let (a, b) = (self.halls[self.hall("foundry")?].clone(), self.halls[self.hall("gauge_hall")?].clone());
                let along = (a.x - b.x).abs() < (a.z - b.z).abs();
                let half = if along { a.hx } else { a.hz };
                for w in -half..=half {
                    for u in -1..=2 {
                        let (x, z) = if along { (a.x + w, a.z + u) } else { (a.x + u, a.z + w) };
                        self.put(x, a.y - 2, z, OBSIDIAN);
                        self.cells.push(([x, a.y - 1, z], Show::If(When::Gate(GOAL), LAVA_CRUST, LAVA)));
                    }
                }
            },
            puzzle::Kind::Signal { bearing, .. } => {
                const MARK: [i32; 3] = [M_COPPER, SKY_GLASS, EMERALD_MARBLE];
                // quarters round from north, as sides: north is where the way in lies
                let (nx, nz) = spin(0, -1, self.turns);
                let wind = |q: u8, turn: i32| {
                    let mut d = [nx, nz];
                    for _ in 0..q as i32 + turn {
                        d = [-d[1], d[0]];
                    }
                    d
                };
                for (k, name) in ["west_antenna", "east_antenna", "far_antenna"].into_iter().enumerate() {
                    let i = self.hall(name)?;
                    let h = self.halls[i].clone();
                    self.act(i, Do::Dial(k as u8), [h.x, h.y, h.z], at(prop::TELESCOPE, 3, 0), 3);
                    for q in 0..4u8 {
                        let d = wind(q, 0);
                        self.cells.push(([h.x + 2 * d[0], h.y - 1, h.z + 2 * d[1]], Show::If(When::Dial(k, q), LAMP, BR_SLATE)));
                        if q == 0 {
                            self.wall_at(h.x + 3 * d[0], h.y - 1, h.z + 3 * d[1], M_GOLD);
                        }
                        // the sign of the antenna in every wall
                        self.wall_at(h.x + d[0] * (h.hx + 1), h.y + 4, h.z + d[1] * (h.hz + 1), MARK[k]);
                    }
                    let l = self.halls[self.hall("listening_array")?].clone();
                    for (h, o) in [(&h, 0), (&l, k as i32 * 2 - 2)] {
                        // a light of its own, here and in the hall of the array
                        let (x, z) = if h.hx >= h.hz { (h.x + o, h.z) } else { (h.x, h.z + o) };
                        self.cells.push(([x, h.y + h.h, z], Show::If(When::Fits(k), LAMP, BR_SLATE)));
                        self.wall_at(x, h.y - 1, z, MARK[k]);
                    }
                }
                let i = self.hall("map_room")?;
                let h = self.halls[i].clone();
                let turn = self.r.n(4);
                for z in -4..=4i32 {
                    for x in -4..=4i32 {
                        if x * x + z * z <= 17 {
                            self.wall_at(h.x + x, h.y - 1, h.z + z, POLISHED_LIMESTONE);
                        }
                    }
                }
                let d = wind(0, turn);
                self.wall_at(h.x + 4 * d[0], h.y - 1, h.z + 4 * d[1], M_GOLD);
                for k in 0..3usize {
                    let d = wind(bearing[k], turn);
                    // two signs may stand in the same direction
                    let far = 1 + k as i32;
                    self.wall_at(h.x + far * d[0], h.y - 1, h.z + far * d[1], MARK[k]);
                }
                self.wall_at(h.x, h.y - 1, h.z, BR_SLATE);
                self.fix(i, prop::MAPTABLE, Do::Clue(0), 2)?;
            },
        }
        let [goal, _, _, pages, second] = cast(self.kind);
        for (name, id, mark) in [(goal, CHEST, 2), (pages, at(prop::LECTERN, 0, 0), 1), (second, CHEST, 9)] {
            let i = self.hall(name)?;
            let taken: Vec<[i32; 3]> = self.acts.iter().filter(|a| a.room == i).map(|a| a.at).collect();
            let (p, s, _) = *self.spots(i).iter().find(|q| taken.iter().all(|t| (t[0] - q.0[0]).abs() + (t[2] - q.0[2]).abs() > 1)).ok_or("no place for a chest")?;
            self.put(p[0], p[1], p[2], if id == CHEST { CHEST } else { at(id & 255, s as i32, 0) });
            self.keep.push((i, [p[0] + SIDE[s][0], p[1], p[2] + SIDE[s][1]]));
            if mark < 9 {
                self.marks[mark] = Some(p);
            }
        }
        Ok(())
    }

    /// Can one get from every doorway and every thing to use to all others?
    fn passable(&self, i: usize) -> bool {
        let h = &self.halls[i];
        let keys: Vec<[i32; 3]> = self.keep.iter().filter(|k| k.0 == i && k.1[1] == h.y).map(|k| k.1).collect();
        let Some(&first) = keys.first() else { return true };
        let (w, d) = (2 * h.hx + 1, 2 * h.hz + 1);
        let ix = |p: [i32; 3]| ((p[0] - h.x + h.hx) + (p[2] - h.z + h.hz) * w) as usize;
        let mut seen = vec![false; (w * d) as usize];
        let free = |x: i32, z: i32| {
            let a = self.get(x, h.y, z);
            (a == AIR || self.f.is(a, K_PLANT) || a & 255 == prop::RUG) && self.get(x, h.y + 1, z) == AIR && self.f.full(self.get(x, h.y - 1, z))
        };
        let mut todo = VecDeque::from([first]);
        seen[ix(first)] = true;
        while let Some(p) = todo.pop_front() {
            for [dx, dz] in SIDE {
                let q = [p[0] + dx, p[1], p[2] + dz];
                if (q[0] - h.x).abs() <= h.hx && (q[2] - h.z).abs() <= h.hz && !seen[ix(q)] && free(q[0], q[2]) {
                    seen[ix(q)] = true;
                    todo.push_back(q);
                }
            }
        }
        keys.iter().all(|&k| (k[0] - h.x).abs() > h.hx || (k[2] - h.z).abs() > h.hz || seen[ix(k)])
    }
    fn try_put(&mut self, i: usize, p: [i32; 3], v: i32) -> bool {
        if self.get(p[0], p[1], p[2]) != AIR || self.keep.iter().any(|k| k.0 == i && (k.1[0] - p[0]).abs() + (k.1[2] - p[2]).abs() < 2) || !self.f.full(self.get(p[0], p[1] - 1, p[2])) || self.set.contains(&[p[0], p[1] - 1, p[2]]) {
            return false;
        }
        self.put(p[0], p[1], p[2], v);
        if self.passable(i) {
            return true;
        }
        self.put(p[0], p[1], p[2], AIR);
        false
    }
    fn furnish(&mut self) {
        for i in 0..self.halls.len() {
            let h = self.halls[i].clone();
            if h.well || h.name == "garden" {
                continue;
            }
            // light first, on the walls or in the ceiling
            if self.m.lamp == LAMP {
                for z in (-h.hz + 2..h.hz).step_by(5) {
                    for x in (-h.hx + 2..h.hx).step_by(5) {
                        let p = [h.x + x, h.y + h.h, h.z + z];
                        if self.get(p[0], p[1], p[2]) != NONE && self.get(p[0], p[1], p[2]) != voxel(self.f, CLEAR_GLASS) && !self.cells.iter().any(|c| c.0 == p) {
                            self.put(p[0], p[1], p[2], LAMP);
                        }
                    }
                }
            } else {
                for s in 0..4usize {
                    let [dx, dz] = SIDE[s];
                    let half = if s < 2 { h.hz } else { h.hx };
                    for c in (-half + 1..half).step_by(5) {
                        let p = [h.x + dx * h.hx + dz.abs() * c, h.y + 2, h.z + dz * h.hz + dx.abs() * c];
                        let wall = self.get(p[0] + dx, p[1], p[2] + dz);
                        if self.get(p[0], p[1], p[2]) == AIR && wall != NONE && self.f.full(wall) && !self.set.contains(&[p[0] + dx, p[1], p[2] + dz]) {
                            self.put(p[0], p[1], p[2], at(self.m.lamp, s as i32 ^ 1, 0));
                        }
                    }
                }
            }
            if h.hx.min(h.hz) >= 5 && h.h >= 6 && !h.name.ends_with("_wing") && !h.name.ends_with("_antenna") && !h.name.ends_with("_floor") {
                // pillars, two rows along the longer side
                let long = h.hx >= h.hz;
                let (a, b) = if long { (h.hx, h.hz) } else { (h.hz, h.hx) };
                for u in (3 - a..=a - 3).step_by(4) {
                    for w in [2 - b, b - 2] {
                        let (x, z) = if long { (h.x + u, h.z + w) } else { (h.x + w, h.z + u) };
                        let v = self.f.sh(self.m.wall[1], S_PILLAR);
                        if self.try_put(i, [x, h.y, z], v) {
                            for y in 1..h.h {
                                if self.get(x, h.y + y, z) == AIR {
                                    self.put(x, h.y + y, z, v);
                                }
                            }
                        }
                    }
                }
            }
            let (walls, rows) = decor(h.name);
            if let Some((id, a, b)) = rows {
                for z in (-h.hz + 2..=h.hz - 2).step_by(b as usize) {
                    for x in (-h.hx + 2..=h.hx - 2).step_by(a as usize) {
                        if self.r.next() < 0.14 {
                            continue;
                        }
                        let side = (self.turns ^ 2) & 3;
                        let v = if (128..256).contains(&id) { at(id, side, 0) } else { id };
                        self.try_put(i, [h.x + x, h.y, h.z + z], v);
                    }
                }
            }
            let mut l = self.spots(i);
            for k in (1..l.len()).rev() {
                l.swap(k, self.r.n(k as i32 + 1) as usize);
            }
            let want = (h.hx + h.hz) as usize * 3 / 4 + 2;
            let mut n = 0;
            for (p, s, _) in l {
                if n >= want {
                    break;
                }
                let id = walls[n % walls.len()];
                let [dx, dz] = SIDE[s];
                let wide = home::WIDE.contains(&id);
                if wide && ![1, -1].iter().all(|&k| self.get(p[0] + dz * k, p[1], p[2] + dx * k) == AIR) {
                    continue;
                }
                let v = if (128..256).contains(&id) || matches!(id, SHELF | FURNACE | BENCH) { at(id, s as i32, 0) } else { id };
                n += usize::from(self.try_put(i, p, if matches!(id, SHELF | BENCH | FURNACE) { id } else { v }));
            }
            if self.kind != D::Refuge && self.kind != D::Signal {
                for _ in 0..3 {
                    let p = [h.x + self.r.n(2 * h.hx + 1) - h.hx, h.y, h.z + self.r.n(2 * h.hz + 1) - h.hz];
                    let v = [prop::WEB, prop::BONEPILE, prop::VASES][self.r.n(3) as usize];
                    self.try_put(i, p, at(v, 3, 0));
                }
            }
        }
    }

    /// Those who live there. Not in the first rooms, and not where something has to be worked out.
    fn people(&mut self) -> Vec<Dweller> {
        let m = self.s.might;
        let (main, odd, keeper, breed) = match self.kind {
            D::Abbey => (Kind::Glob, Kind::Skitter, Kind::Glob, Breed::Moss),
            D::Mint => (Kind::Boneling, Kind::Wax, Kind::Boneling, Breed::Tide),
            D::Refuge => (Kind::Gutter, Kind::Boneling, Kind::Golem, Breed::Plain),
            D::Ember => (Kind::Gruk, Kind::Glob, Kind::Golem, Breed::Ember),
            D::Signal => (Kind::Boneling, Kind::Gutter, if m > 0.45 { Kind::Lich } else { Kind::Boneling }, Breed::Star),
            _ => (Kind::Boneling, Kind::Hound, if m > 0.45 { Kind::Lich } else { Kind::Boneling }, Breed::Grave),
        };
        let [goal, boss, warden, ..] = cast(self.kind);
        let near: Vec<usize> = self.ties.iter().filter(|t| t.0 == 0 || t.1 == 0).map(|t| t.0 + t.1).collect();
        let mut o: Vec<Dweller> = vec![];
        for i in 0..self.halls.len() {
            let h = self.halls[i].clone();
            let special = h.name == boss || h.name == warden;
            if h.well || h.name == goal || near.contains(&i) || !special && (self.acts.iter().any(|a| a.room == i) || h.name == "garden") {
                continue;
            }
            let n = i32::from(special) + if self.r.next() < 0.75 { 1 + i32::from(self.r.next() < m) } else { 0 };
            for k in 0..n {
                let role = if k > 0 { PLAIN } else if h.name == boss { BOSS } else if h.name == warden { WARDEN } else { PLAIN };
                let kind = if role == BOSS { keeper } else if role == PLAIN && self.r.next() < 0.3 { odd } else { main };
                let spot = (0..40).find_map(|_| {
                    let (x, z) = (h.x + self.r.n(2 * h.hx - 1) - h.hx + 1, h.z + self.r.n(2 * h.hz - 1) - h.hz + 1);
                    if h.name == "cloister" && (x - h.x).abs().max((z - h.z).abs()) < 10 {
                        return None;
                    }
                    let free = (0..3).all(|y| self.get(x, h.y + y, z) == AIR) && self.f.full(self.get(x, h.y - 1, z));
                    let clear = self.keep.iter().all(|k| (k.1[0] - x).abs() + (k.1[2] - z).abs() > 3 || k.0 != i);
                    (free && clear).then_some([x as f64 + 0.5, h.y as f64, z as f64 + 0.5])
                });
                let Some(at) = spot else { continue };
                let id = match role {
                    WARDEN => 0,
                    BOSS => 1,
                    _ => (o.len() as i32 + 2).min(62),
                };
                let plain = matches!(kind, Kind::Hound | Kind::Gutter | Kind::Wax | Kind::Gruk | Kind::Skitter);
                let might = match role {
                    WARDEN => m + 0.35,
                    BOSS => m + 0.8,
                    _ => m * (0.6 + self.r.next() * 0.5),
                };
                o.push(Dweller { at, kind, breed: if plain { Breed::Plain } else { breed }, role, id, might, out: false });
            }
        }
        o
    }

    // ------------------------------------------------------------ the land above
    /// The buildings over the stairs. Gives the place in front of the other way out.
    fn surface(&mut self) -> Option<[i32; 3]> {
        let h = self.halls[0].clone();
        let len = h.h + 4;
        // the landing begins here, and the building in front of it
        let z0 = -(len / 2);
        let mut b = Blueprint::default();
        let front = match self.kind {
            D::Refuge => self.cottage(&mut b, z0, len),
            _ => {
                self.house(&mut b, z0, len);
                z0 - 2
            },
        };
        let (x, z) = spin(0, front - 1, self.turns);
        let y = h.up;
        self.marks[3] = Some([h.x + x, y, h.z + z]);
        let mut p = std::mem::replace(&mut self.p, Plan::new([0; 3], "realm"));
        self.g.stamp(&mut p, &solid(self.f, &b), h.x, y, h.z, self.turns);
        self.apron(&mut p, &h, y, front);
        // worn ground that leads away from the door
        let mut worn = [0., front as f64 - 1.];
        for k in 0..34 {
            let w = sin(k as f64 * 0.31 + self.r.next() * 0.4) * 0.45;
            worn = [worn[0] + w, worn[1] - 0.9];
            for o in 0..2 {
                if self.r.next() < if k < 6 { 0.95 } else if self.kind == D::Refuge { 0.5 } else { 0.72 } {
                    let (x, z) = spin(worn[0].round() as i32 + o, worn[1].round() as i32, self.turns);
                    let q = [h.x + x, h.z + z];
                    if !p.foot.contains(&(q[0], q[1])) {
                        let y = self.g.ground_y(q[0] as f64 + 0.5, q[1] as f64 + 0.5);
                        p.paint(q[0], y, q[1], PATH, 0, 0);
                    }
                }
            }
        }
        self.landmarks(&mut p, &h, front);
        let exit = self.halls.iter().find(|h| h.name == "out").cloned().map(|h| {
            let len = h.h + 4;
            let z0 = -(len / 2);
            let mut b = Blueprint::default();
            let m = &self.m;
            for z in z0 - 1..=z0 + len {
                for x in -3..=3i32 {
                    let e = x.abs() == 3 || z == z0 - 1 || z == z0 + len;
                    if e {
                        for y in -1..3 {
                            b.set(x, y, z, if y == 2 { m.trim } else { m.wall[1] });
                        }
                    }
                    b.set(x, 3, z, if e { self.f.sh(m.wall[0], S_SLAB) } else { m.wall[0] });
                }
            }
            for x in -1..=1 {
                for y in 0..2 {
                    b.set(x, y, z0 - 1, AIR);
                    let (wx, wz) = spin(x, z0 - 1, self.turns);
                    self.cells.push(([h.x + wx, h.up + y, h.z + wz], Show::If(When::Gate(GOAL), AIR, at(prop::BARS, if self.turns & 1 == 1 { 1 } else { 3 }, 0))));
                }
                b.set(x, -1, z0 - 2, m.way);
            }
            hollow(&mut b, [-2, z0, 2, z0 + len - 1], 2);
            hollow(&mut b, [-2, z0 - 2, 2, z0 - 2], 3);
            self.g.stamp(&mut p, &solid(self.f, &b), h.x, h.up, h.z, self.turns);
            self.apron(&mut p, &h, h.up, z0 - 2);
            let (x, z) = spin(0, z0 - 3, self.turns);
            [h.x + x, h.up, h.z + z]
        });
        self.p = p;
        exit
    }
    /// Ground in front of a door that one can walk, whatever the land does there.
    fn apron(&mut self, p: &mut Plan, h: &Hall, y: i32, front: i32) {
        for u in 0..14i32 {
            for x in -3 - u / 3..=3 + u / 3 {
                let (wx, wz) = spin(x, front - u, self.turns);
                let q = (h.x + wx, h.z + wz);
                if p.foot.contains(&q) {
                    continue;
                }
                let land = self.g.column(q.0 as f64 + 0.5, q.1 as f64 + 0.5).h;
                let side = (x.abs() - 1).max(0) as f64;
                let far = (u as f64 - 1.).max(0.) * 0.4 + side * side * 0.14;
                let to = land.clamp(y as f64 + 0.05 - far, y as f64 + 0.05 + far);
                p.soil.remove(&q);
                if (to - land).abs() > 0.04 {
                    p.level.insert(q, [land as f32, to as f32]);
                    p.grow(q.0, q.1);
                }
            }
        }
    }
    /// A house over the stairs, in the manner of its family, with the door in front of the landing.
    fn house(&mut self, b: &mut Blueprint, z0: i32, len: i32) {
        let f = self.f;
        let (wall, base, roof, tall) = match self.kind {
            D::Abbey => (MOSSBOUND_RUINS, FIELDSTONE, THATCH, 4),
            D::Mint => (POLISHED_GRANITE, LANE_COBBLESTONE, OXIDIZED_COPPER, 5),
            D::Ember => (RIVETED_STEEL, BR_SLATE, BR_SLATE, 3),
            D::Signal => (REINFORCED_CONCRETE, REINFORCED_CONCRETE, REINFORCED_CONCRETE, 3),
            _ => (GOTHIC_ASHLAR, CRUMBLING_MASONRY, SCALLOPED_BLACK_SLATE, 5),
        };
        let (z1, z2) = (z0 - 1, z0 + len);
        for z in z1..=z2 {
            for x in -3..=3i32 {
                let e = x.abs() == 3 || z == z1 || z == z2;
                if e {
                    for y in -1..tall {
                        let post = x.abs() == 3 && (z - z1) % 4 == 0;
                        b.set(x, y, z, if y < 1 { base } else if post { self.m.trim } else { wall });
                    }
                    if x.abs() == 3 && (z - z1) % 4 == 2 && tall > 3 {
                        b.set(x, 2, z, if self.kind == D::Crypt { STAINED_GLASS } else { SMOKE_GLASS });
                    }
                }
            }
        }
        if matches!(self.kind, D::Ember | D::Signal) {
            // flat, with earth over it
            for z in z1..=z2 {
                for x in -3..=3 {
                    b.set(x, tall, z, roof);
                    if z > z1 + 1 {
                        b.set(x, tall + 1, z, f.sh(GRASS, S_SLAB));
                    }
                }
            }
        } else {
            for x in -4..=4i32 {
                let y = tall + 4 - x.abs();
                for z in z1 - 1..=z2 + 1 {
                    if x != 0 {
                        // rises towards the middle
                        b.set(x, y - 1, z, f.sh(roof, S_STAIR + if x < 0 { 0 } else { 1 }));
                    } else {
                        b.set(x, y - 1, z, f.sh(roof, S_SLAB));
                    }
                }
                if x.abs() < 3 {
                    for q in tall..y - 1 {
                        b.set(x, q, z1, wall);
                        b.set(x, q, z2, wall);
                    }
                }
            }
        }
        for x in -1..=1 {
            for y in 0..3 {
                b.set(x, y, z1, AIR);
            }
            b.set(x, -1, z1, self.m.way);
            b.set(x, -1, z1 - 1, self.m.way);
        }
        hollow(b, [-2, z0, 2, z0 + len - 1], tall - 1);
        hollow(b, [-2, z1 - 1, 2, z1 - 1], 3);
        b.set(-2, 1, z0, at(prop::WALL_LAMP, 1, 0));
    }
    /// The caretaker's cottage of a shelter: one room that has sunk on one side, and stairs behind its rear wall where that has shifted.
    fn cottage(&mut self, b: &mut Blueprint, z0: i32, len: i32) -> i32 {
        let f = self.f;
        let (back, front) = (z0 - 1, z0 - 10);
        for z in front..=back {
            for x in -5..=5i32 {
                let e = x.abs() == 5 || z == front || z == back;
                b.set(x, -1, z, if (x * 3 + z * 5).rem_euclid(7) == 0 { MOSS } else { WEATHERED_OAK });
                for y in 0..4 {
                    // one side has sunk, and the wall there is broken
                    let gone = x > 2 && y > 2 - (z - front) / 5 && z < back;
                    if e && !gone {
                        let post = x.abs() == 5 && (z == front || z == back);
                        b.set(x, y, z, if y == 0 { FIELDSTONE } else if post { SMOKED_OAK_BEAMS } else { LIME_PLASTER });
                    }
                }
            }
        }
        for x in -6..=6i32 {
            let sunk = i32::from(x > 1) + i32::from(x > 3);
            let y = 4 + 6 - x.abs() - sunk;
            for z in front - 1..=back + 1 {
                if x > 2 && (x + z * 3).rem_euclid(5) == 0 {
                    continue;
                }
                b.set(x, y - 2, z, if x == 0 { f.sh(BLUE_SLATE, S_SLAB) } else { f.sh(BLUE_SLATE, S_STAIR + if x < 0 { 0 } else { 1 }) });
            }
            if x.abs() < 5 {
                for q in 4..y - 2 {
                    b.set(x, q, front, LIME_PLASTER);
                    b.set(x, q, back, LIME_PLASTER);
                }
            }
        }
        b.door(-1, 0, front, 2);
        for x in [-3, 2] {
            b.set(x, 1, front, SMOKE_GLASS);
            b.set(x, 2, front, SMOKE_GLASS);
        }
        // the piece of the rear wall that has moved: steel behind plaster
        for y in 0..3 {
            for x in 1..=2 {
                b.set(x, y, back, AIR);
            }
            b.set(0, y, back, RIVETED_STEEL);
            b.set(3, y, back - 1, if y < 2 { LIME_PLASTER } else { SMOKED_OAK_BEAMS });
        }
        b.set(0, 1, back - 1, at(prop::WHEEL, 2, 0));
        for (x, z, id, side) in [(-4, back - 1, home::VESPER_WARDROBE, 2), (-4, front + 4, home::PILGRIM_COT, 1), (-4, front + 7, home::INGLENOOK_HEARTH, 1), (4, front + 6, prop::CRATE, 0), (-2, front + 5, prop::TABLE, 3), (-1, front + 5, prop::CHAIR, 0), (4, front + 3, prop::WEB, 0), (4, back - 1, prop::BARREL, 2)] {
            b.set(x, 0, z, at(id, side, 0));
        }
        hollow(b, [-4, front + 1, 4, back - 1], 3);
        hollow(b, [-3, front - 1, 1, front - 1], 3);
        hollow(b, [-2, z0, 2, z0 + len - 1], 2);
        // the stairs lie under a bank of earth behind the house
        for z in back + 1..=z0 + len {
            for x in -3..=3i32 {
                let e = x.abs() == 3 || z == z0 + len;
                if e {
                    for y in -1..3 {
                        b.set(x, y, z, REINFORCED_CONCRETE);
                    }
                }
                b.set(x, 3, z, REINFORCED_CONCRETE);
                b.set(x, 4, z, f.sh(GRASS, if x.abs() == 3 { S_SLAB } else { S_CUBE }));
            }
            for (x, s) in [(-4, 0), (4, 1)] {
                b.set(x, 0, z, GRASS);
                b.set(x, 1, z, GRASS);
                b.set(x, 2, z, f.sh(GRASS, S_SLOPE + s));
                b.set(x + x.signum(), 0, z, f.sh(GRASS, S_SLOPE + s));
            }
        }
        // the vent that does not belong to any cottage
        for y in 0..5 {
            b.set(5, y, z0 + len - 2, VENTILATION_SLATS);
        }
        b.set(5, 5, z0 + len - 2, f.sh(RIVETED_STEEL, S_SLAB));
        front - 1
    }
    /// What stands around a way in and shows from afar what it is.
    fn landmarks(&mut self, p: &mut Plan, h: &Hall, front: i32) {
        let f = self.f;
        let t = self.turns;
        let place = |b: &mut Self, p: &mut Plan, bp: &Blueprint, x: i32, z: i32| {
            let (x, z) = spin(x, z, t);
            let (x, z) = (h.x + x, h.z + z);
            if p.foot.contains(&(x, z)) {
                return;
            }
            let y = b.g.ground_y(x as f64 + 0.5, z as f64 + 0.5) + 1;
            let bp = solid(b.f, bp);
            b.g.stamp(p, &bp, x, y, z, t);
        };
        let one = |cells: &[([i32; 3], i32)]| {
            let mut b = Blueprint::default();
            for (q, v) in cells {
                b.set(q[0], q[1], q[2], *v);
            }
            b
        };
        match self.kind {
            D::Catacomb => {
                for k in 0..22 {
                    let (x, z) = ((k % 6 - 3) * 4 + if k % 6 > 2 { 4 } else { -1 } + self.r.n(2), front - 2 - (k / 6) * 5 - self.r.n(2));
                    if x.abs() < 3 {
                        continue;
                    }
                    let stone = [GOTHIC_ASHLAR, CRUMBLING_MASONRY, MIDNIGHT_MARBLE][self.r.n(3) as usize];
                    let b = match self.r.n(6) {
                        0 => one(&[([0, 0, 0], at(prop::STATUE, 2, 0))]),
                        1 => one(&[([0, 0, 0], at(prop::COFFIN, 3, 0))]),
                        2 => one(&[([0, 0, 0], stone), ([0, 1, 0], f.sh(stone, S_PILLAR)), ([0, 2, 0], f.sh(stone, S_SLAB))]),
                        _ => one(&[([0, 0, 0], stone), ([0, 1, 0], f.sh(stone, S_SLAB)), ([0, -1, -1], MOSS)]),
                    };
                    place(self, p, &b, x, z);
                }
                for x in [-12, 12] {
                    for k in 0..5 {
                        let b = one(&[([0, 0, 0], prop::PALISADE), ([0, 0, 1], prop::PALISADE), ([0, 0, 2], f.sh(GOTHIC_ASHLAR, S_PILLAR)), ([0, 1, 2], f.sh(GOTHIC_ASHLAR, S_SLAB))]);
                        place(self, p, &b, x, front - 3 - k * 4);
                    }
                }
            },
            D::Abbey => {
                // what is left of the church: pillars and two arches
                for k in 0..5 {
                    for x in [-7, 7] {
                        let tall = 3 + self.r.n(5);
                        let mut b = Blueprint::default();
                        for y in 0..tall {
                            b.set(0, y, 0, f.sh(HEWN_LIMESTONE, S_PILLAR));
                        }
                        b.set(0, tall, 0, if self.r.n(2) == 0 { TANGLED_ROOTS } else { f.sh(HEWN_LIMESTONE, S_SLAB) });
                        place(self, p, &b, x, front - 2 + k * 5);
                    }
                }
                let mut b = Blueprint::default();
                for x in -5..=5i32 {
                    let top = 8 - x * x / 5;
                    for y in 0..=top + 1 {
                        if x.abs() > 3 || y >= top {
                            b.set(x, y, 0, if (x + y) % 3 == 0 { MOSSBOUND_RUINS } else { HEWN_LIMESTONE });
                        }
                    }
                }
                place(self, p, &b, 0, front - 8);
            },
            D::Mint => {
                for (x, z, id) in [(-6, front, prop::GOODS), (6, front, prop::CRATE), (-6, front + 3, prop::BARREL), (6, front + 4, prop::GOODS)] {
                    place(self, p, &one(&[([0, 0, 0], at(id, 2, 0))]), x, z);
                }
                for x in [-3, 3] {
                    let b = one(&[([0, 0, 0], POLISHED_GRANITE), ([0, 1, 0], f.sh(POLISHED_GRANITE, S_PILLAR)), ([0, 2, 0], OXIDIZED_COPPER), ([0, 3, 0], at(prop::BRAZIER, 3, 0))]);
                    place(self, p, &b, x, front - 5);
                }
            },
            D::Ember => {
                // the broken tram: sleepers and iron, with gaps, past a cold kiln
                for k in 0..26 {
                    if self.r.next() < 0.25 {
                        continue;
                    }
                    let x = sin(k as f64 * 0.16) * 4.;
                    let (x, z) = spin(x.round() as i32, front - 2 - k, t);
                    let (x, z) = (h.x + x, h.z + z);
                    let y = self.g.ground_y(x as f64 + 0.5, z as f64 + 0.5);
                    p.paint(x, y, z, PATH, 0, 0);
                    for o in [-1, 1] {
                        let (ox, oz) = spin(o, 0, t);
                        let y = self.g.ground_y((x + ox) as f64 + 0.5, (z + oz) as f64 + 0.5) + 1;
                        p.add(x + ox, y, z + oz, f.sh(RIVETED_STEEL, S_BOARD_FLOOR), 0);
                    }
                }
                let mut b = Blueprint::default();
                for y in 0..9 {
                    let r = if y < 3 { 3 } else if y < 6 { 2 } else { 1 };
                    for z in -r..=r {
                        for x in -r..=r {
                            let d = x * x + z * z;
                            if d <= r * r + 1 && (d > (r - 1) * (r - 1) || y == 3 && false) {
                                b.set(x, y, z, if (x + y * 3 + z) % 7 == 0 { BLACKSMITH_HEARTH } else { ADOBE_BRICK });
                            }
                        }
                    }
                }
                for y in 0..2 {
                    b.set(0, y, -3, AIR);
                }
                place(self, p, &b, 10, front - 6);
                place(self, p, &one(&[([0, 0, 0], prop::CRATE), ([1, 0, 0], M_COPPER), ([0, 0, 1], prop::SACKS)]), -5, front - 4);
            },
            D::Signal => {
                // the leaning aerial, and its cable that goes under the rocks
                let mut b = Blueprint::default();
                for z in -1..=1 {
                    for x in -1..=1 {
                        b.set(x, 0, z, REINFORCED_CONCRETE);
                    }
                }
                for y in 1..18 {
                    let x = y / 5;
                    b.set(x, y, 0, f.sh(RIVETED_STEEL, S_PILLAR));
                    if y % 5 == 0 {
                        b.set(x - 1, y, 0, f.sh(RIVETED_STEEL, S_PILLAR));
                    }
                    if y > 8 && y % 3 == 0 {
                        for o in [-2, -1, 1, 2] {
                            b.set(x, y, o, at(prop::RAILING, 1, 0));
                        }
                    }
                }
                b.set(3, 18, 0, SIGNAL_LIGHTS);
                place(self, p, &b, -9, front + 2);
                for k in 0..6 {
                    let b = one(&[([0, 0, 0], f.sh(OXIDIZED_COPPER, S_BOARD_FLOOR))]);
                    place(self, p, &b, -8 + k, front + 4);
                }
                for (x, z) in [(-4i32, 6), (5, 3), (4, 8), (-5, 10)] {
                    let b = one(&[([0, 0, 0], ALPINE_SLATE), ([1, 0, 0], ALPINE_SLATE), ([0, 0, 1], COBBLE), ([0, 1, 0], f.sh(ALPINE_SLATE, S_SLAB))]);
                    place(self, p, &b, x + x.signum(), front + z);
                }
            },
            _ => {
                // a garden nobody weeds, and a sign of who lived here
                for (x, z, v) in [(-6, 2, at(prop::SHRUB, 3, 0)), (6, 3, at(prop::SHRUB, 3, 0)), (-7, 5, at(prop::SCARECROW, 2, 0)), (4, -2, at(prop::SIGN, 2, 0)), (-6, 7, at(prop::LOGPILE, 1, 0))] {
                    place(self, p, &one(&[([0, 0, 0], v)]), x, front + z);
                }
            },
        }
    }
}
/// Clears what the land left between these corners, up to a height, where nothing has been set.
fn hollow(b: &mut Blueprint, [x0, z0, x1, z1]: [i32; 4], up: i32) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            for y in 0..=up {
                if !b.has(x, y, z) {
                    b.set(x, y, z, AIR);
                }
            }
        }
    }
}
fn solid(f: &Facts, b: &Blueprint) -> Blueprint {
    let mut o = b.clone();
    o.cells.iter_mut().for_each(|c| c[3] = voxel(f, c[3]));
    o
}
