//! Homes and workshops of the six peoples. A mass says how the boxes of a building lie, a recipe says what a trade needs, and the kit
//! puts them together: every one of them can be entered, and somebody lives or works in it.
use super::kit::{Kit, Palette, Pane, Part, Top};
use super::lib as m;
use super::region::*;
use crate::build::facts::{Facts, at, sh};
use crate::build::houses::House;
use crate::build::ids::*;
use crate::java_random::Random;

/// What a room is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    /// Where the front door leads: the shop of a trade or the living room.
    Front,
    Kitchen,
    Bed,
    Store,
    Study,
}
/// Boxes, stairs (x, z, side, floor) and rooms (inner cells, floor) of a building, before anything is built.
pub struct Mass {
    pub parts: Vec<Part>,
    pub stairs: Vec<[i32; 4]>,
    pub rooms: Vec<(Use, [i32; 4], i32)>,
    /// Partitions: from, to, floor, opening.
    pub splits: Vec<([i32; 2], [i32; 2], i32, i32)>,
}

pub fn palette(folk: i32, r: &mut Random) -> Palette {
    let mut any = |l: &[i32]| l[r.index(l.len() as i32) as usize];
    match folk {
        GREENWAKE => {
            let w = any(&[PLASTER, m::LIME_PLASTER, PLASTER, BR_CLAY]);
            Palette { base: any(&[m::FIELDSTONE, COBBLE]), wall: w, upper: if w == BR_CLAY { PLASTER } else { w }, post: any(&[LOG_OAK, m::SMOKED_OAK_BEAMS]), trim: P_OAK, floor: P_OAK, roof: any(&[THATCH, ROOF_RED, THATCH]), edge: P_OAK, fence: LOG_OAK, pane: Pane::Casement, pitch: 1, over: 1, framed: true }
        }
        STARFALL => {
            let w = any(&[PLASTER, m::PEARL_MARBLE, m::POLISHED_LIMESTONE]);
            Palette { base: any(&[m::POLISHED_LIMESTONE, MARBLE]), wall: w, upper: any(&[PLASTER, w]), post: MARBLE, trim: m::POLISHED_LIMESTONE, floor: P_BIRCH, roof: any(&[ROOF_BLUE, ROOF_TEAL, ROOF_BLUE]), edge: MARBLE, fence: MARBLE, pane: Pane::Arched, pitch: 1, over: 1, framed: false }
        }
        THORNWATCH => Palette { base: any(&[BR_MOSSY, COBBLE]), wall: any(&[m::DARKWOOD_PANELS, m::WEATHERED_OAK, BR_MOSSY]), upper: any(&[PLASTER, m::DARKWOOD_PANELS]), post: any(&[m::SMOKED_OAK_BEAMS, LOG_OAK]), trim: P_PINE, floor: P_PINE, roof: any(&[P_PINE, BR_SLATE, P_PINE]), edge: LOG_OAK, fence: LOG_PINE, pane: Pane::Small, pitch: 2, over: 1, framed: true },
        ASHENVEIL => Palette { base: m::GOTHIC_ASHLAR, wall: any(&[BR_STONE, m::GOTHIC_ASHLAR, m::HEWN_LIMESTONE]), upper: any(&[BR_STONE, m::HEWN_LIMESTONE]), post: BR_SLATE, trim: m::TREFOIL_FRIEZE, floor: m::DARKWOOD_PANELS, roof: BR_SLATE, edge: BR_STONE, fence: BR_SLATE, pane: Pane::Lancet, pitch: 2, over: 1, framed: false },
        BLACKHARBOR => {
            let w = any(&[m::DRIFTWOOD, P_PALM, m::WEATHERED_OAK, P_BIRCH]);
            Palette { base: any(&[m::COASTAL_LIMESTONE, COBBLE]), wall: any(&[w, m::COASTAL_LIMESTONE]), upper: w, post: LOG_PALM, trim: P_PALM, floor: P_PALM, roof: any(&[BR_SLATE, ROOF_TEAL, BR_SLATE, ROOF_RED]), edge: P_PALM, fence: LOG_PALM, pane: Pane::Sash, pitch: 1, over: 1, framed: false }
        }
        _ => Palette { base: any(&[COBBLE, m::FROSTED_GRANITE]), wall: any(&[LOG_PINE, BR_STONE, LOG_PINE]), upper: any(&[P_PINE, LOG_PINE]), post: LOG_PINE, trim: P_PINE, floor: P_PINE, roof: any(&[P_PINE, BR_SLATE, ROOF_BLUE]), edge: LOG_PINE, fence: LOG_PINE, pane: Pane::Deep, pitch: 1, over: 2, framed: false },
    }
}

fn inner(q: &Part) -> [i32; 4] {
    [q.x[0] + 1, q.x[1] - 1, q.z[0] + 1, q.z[1] - 1]
}
/// A box that lies the other way round when s is -1.
fn part(s: i32, a: i32, b: i32, z0: i32, z1: i32, floors: i32, top: Top) -> Part {
    let top = match top {
        Top::Lean(d @ 0..=1) if s < 0 => Top::Lean(1 - d),
        t => t,
    };
    Part::new((a * s).min(b * s), (a * s).max(b * s), z0, z1, floors, top)
}

/// How many masses there are.
pub const MASSES: usize = 10;
/// The masses each people like best, the first ones for homes.
pub const LIKES: [[usize; 5]; 6] = [[0, 1, 2, 7, 9], [6, 2, 3, 8, 5], [3, 1, 9, 2, 5], [5, 3, 4, 8, 1], [4, 0, 9, 1, 7], [7, 2, 0, 5, 1]];

/// The boxes of a building. big asks for a wider front room.
pub fn mass(kind: usize, r: &mut Random, big: bool) -> Mass {
    let s = if r.yes() { 1 } else { -1 };
    let w = i32::from(big) + r.index(2);
    let mut o = Mass { parts: vec![], stairs: vec![], rooms: vec![], splits: vec![] };
    match kind {
        // a cottage with a lean-to kitchen
        0 => {
            let d = 8 + r.index(2);
            let a = part(s, -4 - w, 4, -d, -1, 1, Top::AlongX);
            let b = part(s, 4, 8, -d + 1, -3, 1, Top::Lean(0));
            o.splits.push(([-s, -d + 1], [-s, -d + 3], 0, 99));
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Bed, [a.x[0] + 1, a.x[1] - 1, -d + 1, -d + 3], 0), (Use::Kitchen, inner(&b), 0)];
            o.splits.clear();
            o.parts = vec![a, b];
        }
        // a cross gable: a wing comes forward to the street
        1 => {
            let a = part(s, -6 - w, 4, -11, -3, 2, Top::AlongX);
            let b = part(s, -2, 4 + i32::from(big), -6, -1, 2, Top::AlongZ);
            o.stairs.push([-5 * s - w * s, -5, 2, 0]);
            o.rooms = vec![(Use::Front, inner(&b), 0), (Use::Kitchen, inner(&a), 0), (Use::Bed, inner(&a), 1), (Use::Study, inner(&b), 1)];
            o.parts = vec![a, b];
        }
        // two wings around a corner of the garden
        2 => {
            let a = part(s, -4, 5 + w, -7, -1, 1, Top::AlongX);
            let b = part(s, -4, 2, -13, -5, 2, Top::AlongZ);
            o.stairs.push([-3 * s, -7, 2, 0]);
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Kitchen, inner(&b), 0), (Use::Bed, inner(&b), 1)];
            o.parts = vec![a, b];
        }
        // a stair tower at the corner
        3 => {
            let d = 9 + r.index(2);
            let a = part(s, -5 - w, 3, -d, -1, 2, Top::AlongX).skew(i32::from(r.yes()));
            let b = part(s, 2, 8, -d + 1, -d + 8, 3, Top::Hip);
            o.stairs.push([7 * s, -d + 6, 2, 0]);
            o.stairs.push([6 * s, -d + 3, 3, 1]);
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Store, inner(&b), 0), (Use::Bed, inner(&a), 1), (Use::Study, inner(&b), 2)];
            o.parts = vec![a, b];
        }
        // a tall narrow house of a row, the upper floors over the street
        4 => {
            let n = 2 + i32::from(r.index(3) > 0);
            let a = part(s, -3, 4 + i32::from(big), -11, -1, n, Top::AlongZ).jetty(1);
            o.stairs.push([(a.x[1] - 1) * if s > 0 { 1 } else { 0 } + (a.x[0] + 1) * if s > 0 { 0 } else { 1 }, -4, 2, 0]);
            if n > 2 {
                o.stairs.push([o.stairs[0][0] - s, -7, 3, 1]);
            }
            o.rooms = vec![(Use::Front, [a.x[0] + 1, a.x[1] - 1, -6, -2], 0), (Use::Kitchen, [a.x[0] + 1, a.x[1] - 1, -10, -7], 0), (Use::Bed, inner(&a), 1)];
            if n > 2 {
                o.rooms.push((Use::Study, inner(&a), 2));
            }
            o.parts = vec![a];
        }
        // a high hall with a low aisle beside it
        5 => {
            let a = part(s, -4, 4, -12 - w, -1, 2, Top::AlongZ);
            let b = part(s, 4, 8, -11, -3, 1, Top::Lean(0));
            let c = part(s, -8, -4, -9, -4, 1, Top::Lean(1));
            o.stairs.push([3 * s, -6, 2, 0]);
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Kitchen, inner(&b), 0), (Use::Store, inner(&c), 0), (Use::Bed, inner(&a), 1)];
            o.parts = vec![a, b, c];
        }
        // a terrace above, and a pavilion on it
        6 => {
            let a = part(s, -5 - w, 6, -9, -1, 1, Top::Flat);
            let b = part(s, -1, 6, -9, -2, 2, Top::Hip);
            o.stairs.push([5 * s, -4, 2, 0]);
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Bed, inner(&b), 1)];
            o.parts = vec![a, b];
        }
        // a long house, its gable to the street
        7 => {
            let a = part(s, -4 - w / 2, 4 + w / 2, -14, -1, 1, Top::AlongZ);
            o.splits.push(([a.x[0] + 1, -9], [a.x[1] - 1, -9], 0, s));
            o.rooms = vec![(Use::Front, [a.x[0] + 1, a.x[1] - 1, -8, -2], 0), (Use::Bed, [a.x[0] + 1, a.x[1] - 1, -13, -10], 0)];
            o.parts = vec![a];
        }
        // a round crescent of three boxes stepping back
        8 => {
            let a = part(s, -4, 4, -9, -1, 2, Top::Hip);
            let b = part(s, 3, 9, -11, -3, 1, Top::Flat);
            let c = part(s, -9 - w, -3, -11, -3, 1, Top::Flat);
            o.stairs.push([3 * s, -4, 2, 0]);
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Kitchen, inner(&b), 0), (Use::Store, inner(&c), 0), (Use::Bed, inner(&a), 1)];
            o.parts = vec![a, b, c];
        }
        // two gables side by side, one higher than the other
        _ => {
            let a = part(s, -3, 4, -10, -1, 2, Top::AlongZ).jetty(1);
            let b = part(s, 3, 9 + w, -9, -2, 1, Top::AlongX);
            o.stairs.push([-2 * s, -4, 2, 0]);
            o.rooms = vec![(Use::Front, inner(&a), 0), (Use::Kitchen, inner(&b), 0), (Use::Bed, inner(&a), 1)];
            o.parts = vec![a, b];
        }
    }
    o
}

/// What a trade adds to the outside of its house.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Yard {
    Plain,
    /// An open roof on posts with a hearth under it.
    Forge,
    Logs,
    Stones,
    Herbs,
    Skins,
    Fish,
    Flowers,
    Hives,
    Kiln,
    Dye,
    Tubs,
    Stage,
    Shaft,
    Bread,
    Range,
    Easels,
    Wares,
}
/// The building a trade needs: its name, who works there, the thing the keeper stands at, tools of the front room, of the back room, the
/// outside, and how many work places.
pub struct Recipe {
    pub job: Job,
    pub name: &'static str,
    pub station: i32,
    pub tools: &'static [i32],
    pub store: &'static [i32],
    pub yard: Yard,
}
const fn recipe(job: Job, name: &'static str, station: i32, tools: &'static [i32], store: &'static [i32], yard: Yard) -> Recipe {
    Recipe { job, name, station, tools, store, yard }
}
use home::*;
use prop::*;
/// Every trade but those with a building of their own shape (see `shop`).
pub const RECIPES: [Recipe; 27] = [
    recipe(Job::Scribe, "Scriptorium", LECTERN, &[SHELF, CLOVER_DESK, SHELF, BOOK_NOOK, SHELF, CANDLES], &[SHELF, RAVEN_BUREAU, CHEST, SHELF], Yard::Plain),
    recipe(Job::Smith, "Smithy", ANVIL, &[FURNACE, GRINDSTONE, RACK, BARREL, FURNACE, CHEST], &[RACK, CRATE, BENCH, SACKS], Yard::Forge),
    recipe(Job::Enchanter, "Spellwright's house", LECTERN, &[SHELF, CAULDRON, CANDLES, APOTHECARY_DRAWERS, SHELF], &[SHELF, CRYPT_MIRROR, CHEST, SHELF], Yard::Herbs),
    recipe(Job::Merchant, "Trading house", TABLE, &[CRATE, GOODS, SACKS, CRATE, BARREL, CHEST], &[CRATE, BARREL, SACKS, CRATE, CHEST], Yard::Wares),
    recipe(Job::Baker, "Bakery", BREAD, &[FURNACE, BAKERS_ISLAND, SACKS, BUTTER_CHURN, FURNACE], &[SACKS, SACKS, BARREL, PANTRY_CUPBOARD], Yard::Bread),
    recipe(Job::Tailor, "Tailor's shop", LOOM, &[DUMMY, SPINDLE_WHEEL, DUMMY, LAVENDER_PRESS, TABLE], &[LOOM, CRATE, SHELF, VESPER_WARDROBE], Yard::Dye),
    recipe(Job::Carpenter, "Joiner's workshop", BENCH, &[LOGPILE, TABLE, CHAIR, CRATE, BENCH, GRINDSTONE], &[LOGPILE, LOGPILE, CRATE, CHAIR], Yard::Logs),
    recipe(Job::Mason, "Mason's lodge", GRINDSTONE, &[BENCH, CRATE, VASES, STATUE, BARREL], &[CRATE, STATUE, BARREL, CRATE], Yard::Stones),
    recipe(Job::Herbalist, "Apothecary", CAULDRON, &[HERBALISTS_TABLE, APOTHECARY_DRAWERS, BOTTLES, SHRUB, TABLE], &[STILLROOM_BENCH, SHELF, SHRUB, BARREL], Yard::Herbs),
    recipe(Job::Hunter, "Hunters' lodge", RACK, &[TANNERS_FRAME, FLETCHERS_RACK, TABLE, CHEST, BARREL], &[TANNERS_FRAME, CRATE, SACKS, RACK], Yard::Skins),
    recipe(Job::Gunsmith, "Gunsmith's works", BENCH, &[RACK, ANVIL, RACK, BARREL, FURNACE], &[BARREL, BARREL, CRATE, RACK], Yard::Range),
    recipe(Job::Jeweller, "Jeweller's shop", TABLE, &[CHEST, SHELF, CANDLES, TITHE_COFFER, GRINDSTONE], &[CHEST, TITHE_COFFER, SHELF, CRATE], Yard::Plain),
    recipe(Job::Fisher, "Fishery", BARREL, &[FISHRACK, SACKS, TABLE, CRATE, FISHRACK], &[BARREL, BARREL, CRATE, SACKS], Yard::Fish),
    recipe(Job::Miner, "Miners' house", GRINDSTONE, &[CRATE, BARREL, CRATE, FURNACE, RACK], &[CRATE, CRATE, SACKS, BARREL], Yard::Shaft),
    recipe(Job::Florist, "Flower house", TABLE, &[SHRUB, FLOWERBOX, SHRUB, VASES, FLOWERBOX], &[VASES, SACKS, SHRUB, CRATE], Yard::Flowers),
    recipe(Job::Painter, "Painter's studio", EASEL, &[EASEL, SHELF, TABLE, EASEL, VASES], &[EASEL, CRATE, BARREL, SHELF], Yard::Easels),
    recipe(Job::Potter, "Pottery", WHEEL, &[VASES, FURNACE, VASES, TABLE, WHEEL], &[VASES, VASES, CRATE, SACKS], Yard::Kiln),
    recipe(Job::Bard, "Music hall", HARP, &[LECTERN, SHELF, CHAIR, CHAIR, BARREL], &[BARREL, CRATE, CHEST, SHELF], Yard::Stage),
    recipe(Job::Beekeeper, "Bee house", TABLE, &[HONEYCOMB_HUTCH, BARREL, CANDLES, CRATE, SHELF], &[BARREL, BARREL, CRATE, SACKS], Yard::Hives),
    recipe(Job::Candlemaker, "Chandlery", CAULDRON, &[CANDLES, TABLE, CANDLES, BARREL, SHELF], &[CRATE, BARREL, CANDLES, SACKS], Yard::Tubs),
    recipe(Job::Dollmaker, "Doll workshop", TABLE, &[DOLLS, WHEEL, DOLLS, FURNACE, SHELF], &[DOLLS, CRATE, SHELF, DUMMY], Yard::Wares),
    recipe(Job::Child, "Schoolhouse", LECTERN, &[SHELF, CHAIR, CHAIR, SHELF, TABLE, DOLLS], &[SHELF, CRATE, BOOK_NOOK, CHEST], Yard::Plain),
    recipe(Job::Hewer, "Basalt lodge", ANVIL, &[GRINDSTONE, CRATE, STATUE, FURNACE, BARREL], &[STATUE, CRATE, CRATE, RACK], Yard::Stones),
    recipe(Job::Tender, "Glowcap cellar", CAULDRON, &[SHRUB, BOTTLES, HERBALISTS_TABLE, SHRUB, BARREL], &[SHRUB, SACKS, SHRUB, CRATE], Yard::Herbs),
    recipe(Job::Keeper, "Cistern house", BARREL, &[CAULDRON, VASES, COPPER_SOAKING_TUB, RACK, BARREL], &[BARREL, VASES, BARREL, CRATE], Yard::Tubs),
    recipe(Job::Kilner, "Ember kiln", WHEEL, &[FURNACE, VASES, FURNACE, TABLE, VASES], &[VASES, SACKS, VASES, CRATE], Yard::Kiln),
    recipe(Job::Echo, "House of echoes", BELL, &[LECTERN, CANDLES, HARP, CHAIR, SHELF], &[SHELF, CANDLES, CHEST, VASES], Yard::Plain),
];

const LIVING: [&[i32]; 4] = [&[INGLENOOK_HEARTH, QUILTED_ROCKER, SHELF, COTTAGE_CLOCK, VASES], &[FURNACE, WILLOW_LOVESEAT, BOOK_NOOK, SLIPPER_BENCH, VASES], &[INGLENOOK_HEARTH, PUMPKIN_CHAIR, SPINDLE_WHEEL, CAT_HEARTH_BASKET, SHELF], &[FURNACE, QUILTED_ROCKER, ORCHARD_SIDEBOARD, HARP, SHELF]];
const KITCHEN: [&[i32]; 3] = [&[ROSEHIP_RANGE, PANTRY_CUPBOARD, BARREL, BUTTER_CHURN], &[IRON_COOKSTOVE, BAKERS_ISLAND, SACKS, MOUSE_PANTRY], &[FURNACE, ORCHARD_SIDEBOARD, BARREL, CRATE]];
const SLEEP: [&[i32]; 4] = [&[VESPER_WARDROBE, CHEST, ROSEWOOD_VANITY], &[CHEST, MOSSY_WASHSTAND, SHELF], &[LAVENDER_PRESS, CHEST, PINE_CRADLE], &[CHEST, CLOVER_DESK, VASES]];
const STUDY: [&[i32]; 3] = [&[SHELF, CLOVER_DESK, SHELF, CHEST], &[RAVEN_BUREAU, SHELF, TELESCOPE, CHAIR], &[LOOM, CHEST, QUILTED_ROCKER, SHELF]];

/// Builds for one settlement.
pub struct Arch<'a> {
    pub f: &'a Facts,
    pub folk: i32,
    /// The colours of its state.
    pub dye: [i32; 2],
}

impl<'a> Arch<'a> {
    pub fn kit(&self, seed: i64, job: Job) -> Kit<'a> {
        let mut r = Random::new(seed);
        let p = palette(self.folk, &mut r);
        Kit::new(self.f, p, r, self.dye, job)
    }
    /// A home. n chooses among the masses this people like.
    pub fn home(&self, seed: i64, n: usize) -> House {
        self.house(seed, LIKES[self.folk as usize][n % 5], None)
    }
    /// The workshop of a trade, where its keeper also lives.
    pub fn shop(&self, seed: i64, job: Job, n: usize) -> House {
        match job {
            Job::Miller => self.mill(seed),
            Job::Farmer => self.barn(seed),
            Job::Stargazer => self.observatory(seed),
            _ => {
                let q = RECIPES.iter().find(|q| q.job == job);
                self.house(seed, LIKES[self.folk as usize][n % 5], q)
            }
        }
    }
    fn house(&self, seed: i64, kind: usize, recipe: Option<&Recipe>) -> House {
        let job = recipe.map_or(Job::Villager, |q| q.job);
        let mut k = self.kit(seed, job);
        let o = mass(kind, &mut k.r, recipe.is_some());
        k.parts = o.parts;
        k.shell();
        for q in o.stairs {
            k.stairs(q[0], q[1], q[2], q[3]);
        }
        for (a, b, floor, gap) in o.splits {
            k.split(a, b, floor, gap);
        }
        k.door(0, -1, 3);
        k.goals.push([0, 0, -2]);
        k.windows();
        let y = |floor: i32| floor * k.s;
        let y = [y(0), y(1), y(2), y(3)];
        // whoever needs a place gets it first: work, then beds, then everything else
        if let Some(q) = recipe {
            let (_, a, n) = o.rooms[0];
            if !k.station(a, y[n as usize], q.station) {
                k.h.sound = false;
            }
        }
        let folk = if recipe.is_some() { 1 + k.r.index(2) } else { 2 + k.r.index(2) };
        let beds: Vec<_> = o.rooms.iter().filter(|q| q.0 == Use::Bed).copied().collect();
        for i in 0..folk {
            let (_, a, n) = beds[i as usize % beds.len()];
            let who = if i == 0 { if job == Job::Child { Job::Scribe } else { job } } else if i > 1 || recipe.is_some() && k.one_in(2) { Job::Child } else { Job::Villager };
            k.bed(a, y[n as usize], who);
        }
        for (u, a, n) in o.rooms {
            let y = y[n as usize];
            let (cx, cz) = ((a[0] + a[1]) / 2, (a[2] + a[3]) / 2);
            k.lamp(cx, y + 2, cz);
            let l = match (u, recipe) {
                (Use::Front, Some(q)) => q.tools,
                (Use::Kitchen | Use::Store, Some(q)) => q.store,
                (Use::Front, None) => k.any(&LIVING),
                (Use::Kitchen, None) => k.any(&KITCHEN),
                (Use::Bed, _) => k.any(&SLEEP),
                (Use::Study, _) => k.any(&STUDY),
                (Use::Store, None) => &[CHEST, CRATE, BARREL, SACKS],
            };
            // a table where people eat
            if u == Use::Front && recipe.is_none() && a[1] - a[0] > 5 || u == Use::Kitchen && recipe.is_none() && a[1] - a[0] > 3 {
                k.table(cx + if u == Use::Front { 1 } else { 0 }, y, cz, 1 + i32::from(a[1] - a[0] > 6));
            }
            k.furnish(a, y, l);
            if u != Use::Kitchen && u != Use::Store {
                k.rug(cx, y, cz + 1);
            }
        }
        self.outside(&mut k, job);
        if let Some(q) = recipe {
            self.yard(&mut k, q.yard);
        }
        k.chimney();
        k.done(0)
    }
    /// The front: a lamp and a sign beside the door, a roof over the step where the wall is flat.
    pub fn outside(&self, k: &mut Kit, job: Job) {
        let side = if k.r.yes() { 1 } else { -1 };
        let sign = job.sign();
        if sign >= 0 && k.empty(side, 2, 0) {
            k.set(side, 2, 0, SIGN | (3 | sign << 2) << 8);
        }
        if k.empty(-side, 1, 0) && !k.empty(-side, 1, -1) {
            k.thing(WALL_LAMP, -side, 1, 0, 3, 0);
        }
        // a hood over the step
        if k.one_in(3) && (-1..=1).all(|x| k.empty(x, 2, 0) && k.empty(x, 3, 0)) {
            for x in -1..=1 {
                let v = k.sh(k.p.roof, S_SLOPE + 2);
                k.set(x, 2, 0, v);
            }
        }
        for x in [-2, 2] {
            if k.empty(x, 0, 0) && !k.empty(x, 0, -1) && k.one_in(2) {
                let id = k.any(&[FLOWERBOX, SHRUB, BARREL, FLOWERBOX]);
                k.thing(id, x, 0, 0, 3, 1);
            }
        }
    }
    /// The free stretch of ground beside or behind a house: smallest x, largest x, smallest z, largest z.
    fn plot(&self, k: &Kit, side: i32, w: i32, d: i32) -> [i32; 4] {
        let (x0, x1) = (k.parts.iter().map(|q| q.x[0]).min().unwrap(), k.parts.iter().map(|q| q.x[1]).max().unwrap());
        if side > 0 { [x1 + 1, x1 + w, -d - 1, -2] } else { [x0 - w, x0 - 1, -d - 1, -2] }
    }
    fn yard(&self, k: &mut Kit, yard: Yard) {
        if yard == Yard::Plain {
            return;
        }
        let side = if k.r.yes() { 1 } else { -1 };
        let [x0, x1, z0, z1] = self.plot(k, side, 5, 6);
        let (cx, cz) = ((x0 + x1) / 2, (z0 + z1) / 2);
        let look = i32::from(side > 0);
        // an open roof on posts for whoever works outside
        let roofed = matches!(yard, Yard::Forge | Yard::Logs | Yard::Stones | Yard::Fish | Yard::Kiln | Yard::Tubs | Yard::Stage | Yard::Shaft);
        let ground = match yard {
            Yard::Forge | Yard::Stones | Yard::Kiln | Yard::Shaft => k.p.base,
            Yard::Stage | Yard::Fish => P_OAK,
            _ => 0,
        };
        if ground != 0 {
            k.fill([x0, -1, z0], [x1, -1, z1], ground);
        }
        if roofed {
            let far = if side > 0 { x1 } else { x0 };
            let post = k.sh(k.p.fence, S_PILLAR);
            for z in [z0, z1] {
                k.fill([far, 0, z], [far, 2, z], post);
            }
            for z in z0 - 1..=z1 + 1 {
                for x in x0..=x1 {
                    let u = if side > 0 { x1 - x } else { x - x0 };
                    let v = k.sh(k.p.roof, if u & 1 == 0 { S_SLAB } else { S_SLAB_TOP });
                    if k.empty(x, 3 + u / 2, z) {
                        k.set(x, 3 + u / 2, z, v);
                    }
                }
            }
        }
        let mut put = |id: i32, x: i32, z: i32, s: i32| {
            if k.empty(x, 0, z) {
                k.put(id, x, 0, z, s);
            }
        };
        match yard {
            Yard::Forge => {
                put(ANVIL, cx, cz, look);
                put(FURNACE, cx, z0, 3);
                put(CAULDRON, x1, z0, 3);
                put(BARREL, x0, z0, 3);
                put(GRINDSTONE, cx, z1, 2);
            }
            Yard::Logs => [(x0, z0), (cx, z0), (x1, z0), (cx, cz)].into_iter().for_each(|(x, z)| put(if (x, z) == (cx, cz) { BENCH } else { LOGPILE }, x, z, 3)),
            Yard::Stones => {
                put(STATUE, cx, z0, 3);
                put(CRATE, x0, z0, 3);
                put(GRINDSTONE, cx, cz, look);
                k.set(x1, 0, z0, k.p.base);
                k.set(x1, 0, z0 + 1, sh(BR_STONE, S_SLAB));
            }
            Yard::Herbs | Yard::Flowers => {
                for z in (z0..=z1).step_by(2) {
                    for x in x0..=x1 {
                        k.set(x, -1, z, if yard == Yard::Herbs { MOSS } else { GRASS } | PLACED);
                        let id = if yard == Yard::Herbs { k.any(&[FERN, GLOWCAP, HEATHER, BERRY]) } else { k.any(&[FL_RED, FL_YELLOW, FL_BLUE, FL_WHITE]) };
                        k.set(x, 0, z, id);
                    }
                }
            }
            Yard::Skins => [(x0, TANNERS_FRAME), (x1, RACK)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Fish => [(x0, FISHRACK), (cx, FISHRACK), (x1, BARREL)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Hives => [(x0, z0), (x1, z0), (cx, cz), (x0, z1)].into_iter().for_each(|(x, z)| put(HIVE, x, z, 3)),
            Yard::Kiln => {
                for z in z0..z0 + 3 {
                    for x in cx - 1..=cx + 1 {
                        for y in 0..3 {
                            k.set(x, y, z, if (x, z) == (cx, z0 + 1) && y < 2 { AIR } else { BR_CLAY });
                        }
                    }
                }
                k.set(cx, 0, z0 + 2, FURNACE);
                k.thing(VASES, x0, 0, z1, 3, 1);
                k.thing(CHIMNEYPOT, cx, 6, z0 + 1, 3, 0);
                k.fill([cx, 3, z0 + 1], [cx, 5, z0 + 1], BR_CLAY);
                k.h.smoke.push([cx, 6, z0 + 1, 3]);
            }
            Yard::Dye => [(x0, CAULDRON), (cx, CAULDRON), (x1, BANNER)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Tubs => [(x0, CAULDRON), (cx, BARREL), (x1, BARREL)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Stage => [(x0, BANNER), (cx, HARP), (x1, BANNER)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Shaft => {
                put(CRATE, x0, z0, 3);
                put(CRATE, x0, z0 + 1, 3);
                put(GRINDSTONE, x1, z0, 3);
                k.set(cx, 0, cz, COPPER | PLACED);
                k.set(cx + 1, 0, cz, COAL | PLACED);
            }
            Yard::Bread => [(x0, SACKS), (cx, SACKS), (x1, LOGPILE)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Range => [(x0, DUMMY), (x1, DUMMY), (cx, HAY)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            Yard::Easels => [(x0, EASEL), (cx, CHAIR), (x1, STATUE)].into_iter().for_each(|(x, id)| put(id, x, z0, 3)),
            _ => [(x0, CRATE), (cx, GOODS), (x1, BARREL)].into_iter().for_each(|(x, id)| put(id, x, z1, 3)),
        }
    }

    // ------------------------------------------------------------ trades with a shape of their own
    /// A farmhouse and its barn under one long roof.
    fn barn(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Farmer);
        let s = if k.r.yes() { 1 } else { -1 };
        let a = part(s, -4, 5, -8, -1, 2, Top::AlongX);
        let b = part(s, 5, 15, -10, -1, 1, Top::AlongX);
        k.parts = vec![a, b];
        k.shell();
        k.split([5 * s, -7], [5 * s, -2], 0, -2);
        k.stairs(4 * s, -3, 2, 0);
        k.door(0, -1, 3);
        // the barn's own gate, two wide
        for x in [10 * s, 11 * s] {
            k.fill([x, 0, -1], [x, 1, -1], AIR);
            k.goals.push([x, 0, -1]);
        }
        k.windows();
        let y = k.s;
        let barn = inner(&b);
        k.station(barn, 0, TROUGH);
        k.bed(inner(&a), y, Job::Farmer);
        k.bed(inner(&a), y, Job::Villager);
        if k.r.yes() {
            k.bed(inner(&a), y, Job::Child);
        }
        k.lamp(0, 2, -4);
        k.lamp(0, y + 2, -4);
        k.lamp(10 * s, 2, -5);
        k.furnish(inner(&a), 0, &[ROSEHIP_RANGE, TABLE, CHAIR, PANTRY_CUPBOARD, BARREL]);
        k.furnish(inner(&a), y, &[CHEST, LAVENDER_PRESS, VASES]);
        k.furnish(barn, 0, &[HAY, HAY, SACKS, HAY, BARREL, SACKS, HAY, CRATE]);
        self.outside(&mut k, Job::Farmer);
        k.chimney();
        if let [x, y, z] = k.peak() {
            k.thing(VANE, x, y + 1, z, 3, 0);
        }
        k.done(0)
    }
    /// A mill: sails on a tapering tower, or for Greenwake a wheel in its race.
    fn mill(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Miller);
        let water = self.folk == GREENWAKE || self.folk == BLACKHARBOR;
        if water {
            let a = Part::new(-4, 5, -11, -1, 2, Top::AlongZ);
            let b = Part::new(-9, -4, -9, -3, 1, Top::Lean(1));
            k.parts = vec![a, b];
            k.shell();
            k.stairs(-3, -5, 2, 0);
            // the wheel: a ring of boards that turns nobody, in a trough of water
            for z in -11..=-1 {
                k.set(7, -1, z, WATER);
                k.set(6, -1, z, k.p.base);
                k.set(8, -1, z, k.p.base);
                k.set(8, 0, z, k.sh(k.p.base, S_SLAB));
                k.set(7, -2, z, k.p.base);
            }
            for y in -1i32..=7 {
                for z in -10i32..=-2 {
                    let d = (y - 3) * (y - 3) + (z + 6) * (z + 6);
                    if (12..=19).contains(&d) {
                        k.set(7, y, z, if (y + z) & 1 == 0 { P_OAK } else { LOG_OAK });
                    } else if d < 12 && (y == 3 || z == -6) {
                        k.set(7, y, z, sh(LOG_OAK, S_FENCE));
                    }
                }
            }
            k.set(6, 3, -6, LOG_OAK);
        } else {
            let a = Part::new(-4, 4, -9, -1, 3, Top::Hip);
            k.parts = vec![a];
            k.shell();
            k.stairs(3, -4, 2, 0);
            k.stairs(2, -7, 3, 1);
            let c = 10;
            for i in 1..=6 {
                for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    k.set(dx * i, c + dy * i, 1, sh(LOG_OAK, S_FENCE));
                    if i > 1 {
                        k.set(dx * i - dx, c + dy * i, 1, sh(WOOL, S_PANEL_X));
                    }
                }
            }
            k.set(0, c, 1, LOG_OAK);
            k.set(0, c, 0, LOG_OAK);
        }
        k.door(0, -1, 3);
        k.windows();
        let y = k.s;
        let a = inner(&k.parts[0].clone());
        k.station(a, 0, GRINDSTONE);
        k.bed(a, y, Job::Miller);
        k.bed(a, y, Job::Villager);
        k.lamp(0, 2, -5);
        k.lamp(0, y + 2, -5);
        k.furnish(a, 0, &[SACKS, SACKS, BARREL, CRATE, SACKS]);
        k.furnish(a, y, &[CHEST, TABLE, CHAIR, SHELF]);
        if water {
            let b = inner(&k.parts[1].clone());
            k.furnish(b, 0, &[SACKS, HAY, BARREL, SACKS]);
        } else {
            k.furnish(a, 2 * y, &[SACKS, CRATE, SACKS]);
        }
        self.outside(&mut k, Job::Miller);
        k.done(0)
    }
    /// A tower of three floors with a dome and a telescope.
    fn observatory(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Stargazer);
        let s = if k.r.yes() { 1 } else { -1 };
        let a = part(s, -4, 4, -9, -1, 3, Top::Flat);
        let b = part(s, 4, 10, -8, -2, 1, Top::Hip);
        k.parts = vec![a, b];
        k.shell();
        k.stairs(3 * s, -4, 2, 0);
        k.stairs(2 * s, -7, 3, 1);
        k.stairs(-3 * s, -4, 2, 2);
        k.door(0, -1, 3);
        k.windows();
        let y = k.s;
        let (a, b) = (inner(&a), inner(&b));
        k.station(a, 0, LECTERN);
        k.bed(a, y, Job::Stargazer);
        k.bed(a, y, Job::Scribe);
        k.furnish(a, 0, &[SHELF, SHELF, MAPTABLE, CHAIR]);
        k.furnish(b, 0, &[IRON_COOKSTOVE, TABLE, CHAIR, BARREL]);
        k.furnish(a, y, &[CHEST, SHELF, CLOVER_DESK]);
        k.furnish(a, 2 * y, &[MAPTABLE, SHELF, SHELF, CHAIR]);
        for i in 0..3 {
            k.lamp(0, i * y + 2, -5);
        }
        // the roof: a ring of glass and a dome over the telescope
        let t = 3 * y;
        k.thing(TELESCOPE, 1, t, -4, 3, 0);
        for q in [-4, 4] {
            for z in [-9, -1] {
                k.fill([q, t, z], [q, t + 2, z], k.p.post);
            }
        }
        for z in -9..=-1 {
            for x in -4i32..=4 {
                let u = 4 - x.abs().max((z + 5i32).abs());
                if x.abs() < 2 && z > -5 && u < 4 {
                    continue; // where it looks out
                }
                let v = k.sh(k.p.roof, S_SLAB);
                k.set(x, t + 3 + u / 2, z, if u & 1 == 0 { v } else { k.p.roof });
            }
        }
        self.outside(&mut k, Job::Stargazer);
        k.done(0)
    }
    #[allow(dead_code)]
    fn flag(&self, k: &mut Kit, x: i32, y: i32, z: i32) {
        k.set(x, y, z, at(PENNANT, 3, self.dye[0]));
    }
}
