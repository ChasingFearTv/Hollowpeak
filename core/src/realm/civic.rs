//! What belongs to everybody: halls, inns, watch houses, shrines, and the landmarks by which each people is known from afar.
use super::arch::{Arch, palette};
use super::kit::{Kit, Part, Top};
use super::lib as m;
use super::region::*;
use crate::build::facts::sh;
use crate::build::houses::House;
use crate::build::ids::*;
use home::*;
use prop::*;

/// Public buildings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Civic {
    Hall,
    Manor,
    Inn,
    Watch,
    Shrine,
    Guild,
    Exchange,
    Granary,
    Archive,
    Baths,
    Infirmary,
    /// What everybody sees first, and the second sight of the town.
    Great,
    Second,
}

type Rect = [i32; 4];
fn inner(q: &Part) -> Rect {
    [q.x[0] + 1, q.x[1] - 1, q.z[0] + 1, q.z[1] - 1]
}

impl Kit<'_> {
    /// Flights of stairs from the ground to the top floor of a part, along its side s, at the back.
    fn climb(&mut self, q: &Part, s: i32, top: i32) {
        let a = inner(q);
        let e = if s > 0 { a[1] } else { a[0] };
        for k in 0..top {
            if k & 1 == 0 {
                self.stairs(e, a[2] + 5, 2, k);
            } else {
                self.stairs(e - s, a[2] + 2, 3, k);
            }
        }
    }
    /// Takes the floor of level k away, so that the room below reaches up.
    fn void(&mut self, a: Rect, k: i32) {
        let y = k * self.s - 1;
        self.fill([a[0], y, a[2]], [a[1], y, a[3]], AIR);
    }
    fn pillars(&mut self, a: Rect, y0: i32, y1: i32, step: i32) {
        let v = self.p.post;
        let mut z = a[2] + 2;
        while z < a[3] {
            for x in [a[0], a[1]] {
                for y in y0..=y1 {
                    if self.empty(x, y, z) {
                        self.set(x, y, z, v);
                    }
                }
            }
            z += step;
        }
    }
    /// Rows of seats that look towards -z, with an aisle in the middle.
    fn pews(&mut self, a: Rect, y: i32, id: i32) {
        let mut z = a[3];
        while z >= a[2] {
            for x in a[0]..=a[1] {
                if x.abs() > 0 && self.empty(x, y, z) {
                    self.put(id, x, y, z, 2);
                }
            }
            z -= 2;
        }
    }
    fn tables(&mut self, a: Rect, y: i32) {
        let mut z = a[2] + 1;
        while z < a[3] {
            let mut x = a[0] + 1;
            while x + 1 <= a[1] {
                self.table(x, y, z, 2);
                x += 4;
            }
            z += 4;
        }
    }
    /// A steep pointed roof over a square, as high as wanted, with something on its tip.
    fn spire(&mut self, cx: i32, cz: i32, half: i32, y: i32, h: i32, tip: i32) {
        let roof = self.p.roof;
        for i in 0..h {
            let q = half as f64 * (1. - i as f64 / h as f64);
            let n = q.round() as i32;
            let low = (half as f64 * (1. - (i + 1) as f64 / h as f64)).round() as i32;
            for z in -n..=n {
                for x in -n..=n {
                    let rim = x.abs().max(z.abs()) == n;
                    if !rim && x.abs().max(z.abs()) <= low - 1 {
                        continue;
                    }
                    let step = low < n && rim;
                    let v = if !step { roof } else if x == -n && z.abs() < n { self.sh(roof, S_SLOPE) } else if x == n && z.abs() < n { self.sh(roof, S_SLOPE + 1) } else if z == -n && x.abs() < n { self.sh(roof, S_SLOPE + 2) } else if z == n && x.abs() < n { self.sh(roof, S_SLOPE + 3) } else if n == 0 { sh(LOG_OAK, S_FENCE) } else { self.sh(roof, S_CORNER + match (x < 0, z < 0) { (true, true) => 0, (false, true) => 1, (false, false) => 2, _ => 3 }) };
                    self.set(cx + x, y + i, cz + z, v);
                }
            }
        }
        self.thing(tip, cx, y + h, cz, 3, 0);
    }
    /// An open belfry: posts, a bell, and nothing between them.
    fn belfry(&mut self, cx: i32, cz: i32, half: i32, y: i32, h: i32) {
        let post = self.p.post;
        for z in -half..=half {
            for x in -half..=half {
                self.set(cx + x, y - 1, cz + z, self.p.floor);
                let edge = x.abs() == half || z.abs() == half;
                for i in 0..h {
                    let v = if x.abs() == half && z.abs() == half { post } else if edge && i == 0 { self.sh(self.p.trim, S_SLAB) } else { AIR };
                    self.set(cx + x, y + i, cz + z, v);
                }
            }
        }
        self.fill([cx - half, y + h, cz - half], [cx + half, y + h, cz + half], post);
        self.thing(BELL, cx, y, cz, 3, 0);
    }
}

/// A public building before it is built.
struct Plan {
    parts: Vec<Part>,
    /// Part, side, top floor.
    climbs: Vec<(usize, i32, i32)>,
    voids: Vec<(Rect, i32)>,
    work: (Rect, i32, i32),
    beds: (Rect, i32, Vec<Job>),
    rooms: Vec<(Rect, i32, &'static [i32])>,
}

impl<'a> Arch<'a> {
    fn raise(&self, k: &mut Kit<'a>, o: &Plan) {
        k.parts = o.parts.clone();
        k.shell();
        for &(i, s, top) in &o.climbs {
            let q = o.parts[i];
            k.climb(&q, s, top);
        }
        for &(a, n) in &o.voids {
            k.void(a, n);
        }
        k.door(0, -1, 3);
        // a door for many: two wings with a step
        k.goals.push([0, 0, -2]);
        k.windows();
        let (a, n, id) = o.work;
        if id != 0 && !k.station(a, n * k.s, id) {
            k.h.sound = false;
        }
    }
    fn settle(&self, k: &mut Kit<'a>, o: &Plan) {
        let (a, n, who) = &o.beds;
        for &j in who {
            k.bed(*a, n * k.s, j);
        }
        for &(a, n, l) in &o.rooms {
            let y = n * k.s;
            k.lamp((a[0] + a[1]) / 2, y + 2, (a[2] + a[3]) / 2);
            k.furnish(a, y, l);
        }
    }

    pub fn civic(&self, seed: i64, kind: Civic) -> House {
        match kind {
            Civic::Hall => self.hall(seed),
            Civic::Manor => self.manor(seed),
            Civic::Inn => self.inn(seed),
            Civic::Watch => self.watch(seed),
            Civic::Shrine => self.shrine(seed),
            Civic::Guild => self.guild(seed),
            Civic::Exchange => self.exchange(seed),
            Civic::Granary => self.simple(seed, Job::Farmer, "granary"),
            Civic::Archive => self.simple(seed, Job::Scribe, "archive"),
            Civic::Baths => self.simple(seed, Job::Keeper, "baths"),
            Civic::Infirmary => self.simple(seed, Job::Herbalist, "infirmary"),
            Civic::Great => self.great(seed),
            Civic::Second => self.second(seed),
        }
    }

    /// The gathering hall: one high room under the ridge, the elder's rooms behind it.
    fn hall(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Elder);
        let a = Part::new(-6, 6, -17, -1, 2, if self.folk == STARFALL { Top::Hip } else { Top::AlongZ });
        let b = Part::new(-11, 11, -16, -8, 2, Top::AlongX);
        let o = Plan { parts: vec![a, b], climbs: vec![(1, 1, 1)], voids: vec![([-4, 4, -13, -3], 1)], work: ([-5, 5, -16, -14], 0, THRONE), beds: ([-10, -6, -15, -9], 1, vec![Job::Elder, Job::Scribe, Job::Guard]), rooms: vec![([-10, -7, -15, -9], 0, &[SHELF, CLOVER_DESK, SHELF, CHEST]), ([7, 10, -15, -9], 0, &[INGLENOOK_HEARTH, PANTRY_CUPBOARD, BARREL]), ([-10, -6, -15, -9], 1, &[CHEST, VESPER_WARDROBE, SHELF]), ([5, 10, -15, -9], 1, &[SHELF, RAVEN_BUREAU, CHEST])] };
        self.raise(&mut k, &o);
        // the elder's own place, and the scribe's at the lectern
        k.pillars([-4, 4, -13, -3], 0, 2, 4);
        k.tables([-3, 3, -9, -4], 0);
        for x in [-2, 2] {
            k.thing(BANNER, x, 0, -16, 3, self.dye[0]);
        }
        for z in [-5, -11] {
            k.lamp(0, 6, z);
        }
        self.settle(&mut k, &o);
        k.rug(0, 0, -11);
        self.outside(&mut k, Job::Elder);
        k.chimney();
        let [x, y, z] = k.peak();
        k.thing(VANE, x, y + 1, z, 3, 0);
        k.done(0)
    }
    fn manor(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Ruler);
        let a = Part::new(-10, 10, -13, -4, 2, Top::AlongX);
        let b = Part::new(-4, 4, -9, -1, 3, if self.folk == STARFALL { Top::Hip } else { Top::AlongZ });
        let c = Part::new(8, 15, -17, -6, 3, Top::Hip);
        let d = Part::new(-14, -8, -17, -6, 2, Top::Hip);
        let o = Plan {
            parts: vec![a, b, c, d],
            climbs: vec![(2, 1, 2)],
            voids: vec![],
            work: ([-3, 3, -12, -6], 0, THRONE),
            beds: ([-9, 7, -12, -6], 1, vec![Job::Ruler, Job::Guard, Job::Guard, Job::Villager]),
            rooms: vec![([-13, -9, -16, -7], 0, &[IRON_COOKSTOVE, PANTRY_CUPBOARD, BAKERS_ISLAND, BARREL, SACKS]), ([-9, 7, -12, -6], 0, &[MOURNING_SETTEE, SHELF, STATUE, INGLENOOK_HEARTH, SHELF, STATUE]), ([9, 14, -16, -7], 0, &[SHELF, CHEST, RACK]), ([-9, 7, -12, -6], 1, &[VESPER_WARDROBE, ROSEWOOD_VANITY, CHEST]), ([-13, -9, -16, -7], 1, &[COPPER_SOAKING_TUB, MOSSY_WASHSTAND, CHEST]), ([9, 14, -16, -7], 1, &[SHELF, SHELF, RAVEN_BUREAU, MAPTABLE]), ([9, 14, -16, -7], 2, &[TELESCOPE, CHEST, SHELF]), ([-3, 3, -8, -2], 1, &[CHAIR, VASES])],
        };
        self.raise(&mut k, &o);
        k.table(-6, 0, -9, 3);
        self.settle(&mut k, &o);
        k.h.posts = vec![[-2, 0, 1, 3], [2, 0, 1, 3]];
        k.chimney();
        k.chimney();
        k.done(1)
    }
    /// The inn: a tap room, a kitchen, and beds for whoever comes late.
    fn inn(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Innkeeper);
        let s = if k.r.yes() { 1 } else { -1 };
        let flip = |q: Part| if s < 0 { Part::new(-q.x[1], -q.x[0], q.z[0], q.z[1], q.floors, q.top) } else { q };
        let a = flip(Part::new(-7, 6, -11, -1, 2, Top::AlongX)).jetty(i32::from(self.folk != FROSTBELL && self.folk != STARFALL));
        let b = flip(Part::new(5, 13, -17, -4, 2, Top::AlongZ));
        let (ia, ib) = (inner(&a), inner(&b));
        let mut who = vec![Job::Innkeeper, Job::Villager];
        if k.r.yes() {
            who.push(Job::Child);
        }
        let o = Plan { parts: vec![a, b], climbs: vec![(0, -s, 1)], voids: vec![], work: (ia, 0, TAVERN_TAP), beds: (ib, 1, who), rooms: vec![(ib, 0, &[IRON_COOKSTOVE, PANTRY_CUPBOARD, SACKS, BARREL, BAKERS_ISLAND, BARREL]), (ia, 0, &[INGLENOOK_HEARTH, BARREL, HARP, SHELF]), (ia, 1, &[PILGRIM_COT, CHEST, PILGRIM_COT, MOSSY_WASHSTAND, PILGRIM_COT, CHEST]), (ib, 1, &[VESPER_WARDROBE, CHEST])] };
        self.raise(&mut k, &o);
        k.tables([-4, 4, -8, -3], 0);
        self.settle(&mut k, &o);
        self.outside(&mut k, Job::Innkeeper);
        k.chimney();
        k.done(0)
    }
    /// Barracks below, a lookout above.
    fn watch(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Guard);
        let s = if k.r.yes() { 1 } else { -1 };
        let a = if s > 0 { Part::new(-8, 3, -10, -1, 1, Top::AlongX) } else { Part::new(-3, 8, -10, -1, 1, Top::AlongX) };
        let b = if s > 0 { Part::new(3, 11, -11, -2, 4, Top::Flat) } else { Part::new(-11, -3, -11, -2, 4, Top::Flat) };
        let o = Plan { parts: vec![a, b], climbs: vec![(1, s, 3)], voids: vec![], work: (inner(&b), 0, RACK), beds: (inner(&a), 0, vec![Job::Guard; 4]), rooms: vec![(inner(&a), 0, &[CHEST, RACK, TABLE, CHEST]), (inner(&b), 0, &[RACK, DUMMY, MAPTABLE]), (inner(&b), 1, &[CHEST, TABLE, CHAIR, SHELF]), (inner(&b), 2, &[CRATE, BARREL, RACK]), (inner(&b), 3, &[TELESCOPE, CRATE])] };
        self.raise(&mut k, &o);
        self.settle(&mut k, &o);
        let q = o.parts[1];
        let y = 4 * k.s;
        k.belfry((q.x[0] + q.x[1]) / 2, (q.z[0] + q.z[1]) / 2, 2, y, 3);
        k.spire((q.x[0] + q.x[1]) / 2, (q.z[0] + q.z[1]) / 2, 3, y + 4, 5, PENNANT);
        k.set(0, 2, 0, at_sign());
        k.done(0)
    }
    /// Seats, an altar, and a small room for whoever keeps the light.
    fn shrine(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Scribe);
        let a = Part::new(-5, 5, -16, -1, 2, if self.folk == STARFALL { Top::Hip } else { Top::AlongZ });
        let b = Part::new(-3, 3, -21, -15, 2, Top::Hip);
        let c = Part::new(4, 11, -15, -7, 1, Top::Lean(0));
        let o = Plan { parts: vec![a, b, c], climbs: vec![], voids: vec![(inner(&a), 1), (inner(&b), 1)], work: ([-2, 2, -20, -17], 0, LECTERN), beds: (inner(&c), 0, vec![Job::Scribe]), rooms: vec![(inner(&c), 0, &[SHELF, CHEST, IRON_COOKSTOVE, CLOVER_DESK]), ([-4, 4, -15, -2], 0, &[CANDLES, CANDLES, STATUE, STATUE, CANDLES])] };
        self.raise(&mut k, &o);
        k.put(ALTAR, 0, 0, -16, 3);
        k.pews([-3, 3, -13, -4], 0, VIGIL_KNEELER);
        for z in [-4, -12] {
            k.lamp(0, 5, z);
        }
        self.settle(&mut k, &o);
        let [x, y, z] = k.peak();
        k.thing(FINIAL, x, y + 1, z, 3, 0);
        k.done(0)
    }
    /// The house of the guilds: three floors and a roof that is higher than all of them.
    fn guild(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Merchant);
        if self.folk != STARFALL {
            k.p.pitch = 2;
        }
        let a = Part::new(-8, 8, -19, -1, 3, Top::AlongZ).jetty(1);
        let ia = inner(&a);
        let o = Plan {
            parts: vec![a],
            climbs: vec![(0, 1, 2)],
            voids: vec![([-5, 4, -10, -4], 1)],
            work: ([-7, 5, -18, -12], 0, TITHE_COFFER),
            beds: ([-7, 5, -18, -2], 2, vec![Job::Merchant, Job::Scribe, Job::Tailor, Job::Jeweller]),
            rooms: vec![(ia, 0, &[CRATE, GOODS, SHELF, CRATE, BARREL, GOODS, SACKS, INGLENOOK_HEARTH, CRATE]), ([-7, 7, -18, -12], 1, &[MAPTABLE, SHELF, CLOVER_DESK, SHELF, RAVEN_BUREAU, SHELF, CHEST]), (ia, 2, &[CHEST, VESPER_WARDROBE, SHELF, CHEST, COTTAGE_CLOCK])],
        };
        self.raise(&mut k, &o);
        k.pillars([-5, 5, -16, -3], 0, 2, 5);
        k.tables([-3, 3, -8, -4], 0);
        self.settle(&mut k, &o);
        for x in [-6, 6] {
            k.thing(BANNER, x, 0, 0, 3, self.dye[0]);
        }
        let [x, y, z] = k.peak();
        k.thing(VANE, x, y + 1, z, 3, 0);
        k.chimney();
        k.done(0)
    }
    /// A market under a roof: open sides below, counting rooms above.
    fn exchange(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Merchant);
        let a = Part::new(-9, 9, -14, -1, 2, if self.folk == STARFALL { Top::Hip } else { Top::AlongX });
        let ia = inner(&a);
        let o = Plan { parts: vec![a], climbs: vec![(0, 1, 1)], voids: vec![], work: ([-8, -3, -13, -9], 0, TABLE), beds: ([-8, 6, -13, -2], 1, vec![Job::Merchant, Job::Scribe]), rooms: vec![(ia, 1, &[CLOVER_DESK, SHELF, CHEST, TITHE_COFFER, SHELF, CRATE, INGLENOOK_HEARTH])] };
        self.raise(&mut k, &o);
        // openings all around the ground floor, wide enough for a cart
        for x in [-6, -5, 5, 6, -1, 1] {
            for y in 0..2 {
                k.set(x, y, -1, AIR);
                if x.abs() > 2 {
                    k.set(x, y, -14, AIR);
                }
            }
        }
        k.set(0, 0, -1, AIR);
        k.set(0, 1, -1, AIR);
        for z in [-5, -6] {
            for y in 0..2 {
                k.set(-9, y, z, AIR);
            }
        }
        k.pillars([-4, 4, -12, -2], 0, 2, 4);
        for (x, z) in [(-7, -4), (-2, -7), (2, -4), (2, -10), (-2, -11)] {
            if k.empty(x, 0, z) {
                k.put(GOODS, x, 0, z, 3);
                k.put(CRATE, x + 1, 0, z, 3);
            }
        }
        self.settle(&mut k, &o);
        k.lamp(0, 2, -4);
        k.lamp(-5, 2, -10);
        k.done(0)
    }
    /// Store houses, archives, baths and the like: a long house with a gallery, furnished for what it is.
    fn simple(&self, seed: i64, job: Job, what: &str) -> House {
        let mut k = self.kit(seed, job);
        let (d, floors) = (15 + k.r.index(3), if what == "baths" { 1 } else { 2 });
        let a = Part::new(-6, 5, -d, -1, floors, if self.folk == STARFALL || what == "baths" { Top::Hip } else { Top::AlongZ });
        let b = Part::new(5, 11, -d + 2, -5, 1, Top::Lean(0));
        let (ia, ib) = (inner(&a), inner(&b));
        let (work, front, back, up): (i32, &'static [i32], &'static [i32], &'static [i32]) = match what {
            "granary" => (TROUGH, &[SACKS, SACKS, HAY, SACKS, BARREL, HAY, SACKS, CRATE, SACKS], &[SACKS, HAY, CRATE], &[SACKS, HAY, SACKS, CRATE, BARREL, SACKS]),
            "archive" => (LECTERN, &[SHELF, SHELF, CLOVER_DESK, SHELF, MAPTABLE, SHELF, BOOK_NOOK, SHELF, SHELF], &[IRON_COOKSTOVE, TABLE, CHAIR], &[SHELF, SHELF, CHEST, SHELF, RAVEN_BUREAU, SHELF]),
            "baths" => (CAULDRON, &[COPPER_SOAKING_TUB, SUNBEAM_SCREEN, COPPER_SOAKING_TUB, MOSSY_WASHSTAND, VASES, COPPER_SOAKING_TUB], &[SLIPPER_BENCH, CHEST, FURNACE], &[]),
            _ => (HERBALISTS_TABLE, &[PILGRIM_COT, APOTHECARY_DRAWERS, PILGRIM_COT, STILLROOM_BENCH, PILGRIM_COT, BOTTLES, PILGRIM_COT], &[CAULDRON, SHELF, SHRUB], &[CHEST, SHELF, PILGRIM_COT, PILGRIM_COT, VASES]),
        };
        let n = floors - 1;
        let o = Plan { parts: vec![a, b], climbs: if n > 0 { vec![(0, -1, 1)] } else { vec![] }, voids: vec![], work: (ia, 0, work), beds: (if n > 0 { ia } else { ib }, n, vec![job, Job::Villager]), rooms: if n > 0 { vec![(ia, 0, front), (ib, 0, back), (ia, 1, up)] } else { vec![(ia, 0, front), (ib, 0, back)] } };
        self.raise(&mut k, &o);
        if what == "baths" {
            for z in -10..=-6 {
                for x in -2..=1 {
                    k.set(x, -1, z, WATER);
                    k.set(x, -2, z, k.p.base);
                }
            }
        }
        self.settle(&mut k, &o);
        self.outside(&mut k, job);
        k.chimney();
        k.done(0)
    }

    // ------------------------------------------------------------ the great landmarks
    fn great(&self, seed: i64) -> House {
        match self.folk {
            GREENWAKE => self.stepped_mill(seed),
            STARFALL => self.observatories(seed),
            THORNWATCH => self.watch_oak(seed),
            ASHENVEIL => self.cathedral(seed),
            BLACKHARBOR => self.beacon(seed),
            _ => self.bell_hall(seed),
        }
    }
    /// Three houses down a stream, each lower than the last, with a wheel at every step and a clock tower at the top.
    fn stepped_mill(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Miller);
        let a = Part::new(-5, 5, -14, -1, 3, Top::AlongX);
        let b = Part::new(4, 13, -12, -2, 2, Top::AlongX);
        let c = Part::new(-13, -4, -13, -4, 1, Top::AlongX);
        let t = Part::new(-4, 4, -21, -13, 7, Top::None);
        let o = Plan { parts: vec![a, b, c, t], climbs: vec![(3, 1, 6)], voids: vec![], work: (inner(&a), 0, GRINDSTONE), beds: (inner(&b), 1, vec![Job::Miller, Job::Miller, Job::Villager]), rooms: vec![(inner(&a), 0, &[SACKS, SACKS, BARREL, HAY, SACKS]), (inner(&b), 0, &[SACKS, CRATE, FURNACE, BAKERS_ISLAND]), (inner(&c), 0, &[SACKS, HAY, SACKS, BARREL]), (inner(&a), 1, &[TABLE, SHELF, CHEST]), (inner(&a), 2, &[SACKS, CRATE, SACKS]), (inner(&t), 3, &[CHEST, SHELF]), (inner(&t), 5, &[COTTAGE_CLOCK, CRATE])] };
        self.raise(&mut k, &o);
        self.settle(&mut k, &o);
        k.belfry(0, -17, 4, 7 * k.s, 3);
        k.spire(0, -17, 5, 7 * k.s + 4, 9, VANE);
        for (x, z0, h) in [(15, -7, 4), (15, -14, 3)] {
            k.fill([x, -1, z0 - 5], [x, -1, z0 + 4], WATER);
            k.fill([x, -2, z0 - 5], [x, -2, z0 + 4], k.p.base);
            for y in -1i32..=2 * h {
                for z in -5i32..=5 {
                    let d = (y - h + 1) * (y - h + 1) + z * z;
                    if d <= h * h + 2 && d >= (h - 1) * (h - 1) + 1 {
                        k.set(x, y, z0 + z, if (y + z) & 1 == 0 { P_OAK } else { LOG_OAK });
                    } else if d < h * h && (y == h - 1 || z == 0) {
                        k.set(x, y, z0 + z, sh(LOG_OAK, S_FENCE));
                    }
                }
            }
            k.set(14, h - 1, z0, LOG_OAK);
        }
        k.chimney();
        k.done(1)
    }
    /// Two towers of different height, and a gallery in the air between them.
    fn observatories(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Stargazer);
        let a = Part::new(-4, 4, -10, -1, 4, Top::Flat);
        let b = Part::new(11, 21, -14, -4, 7, Top::Flat);
        let c = Part::new(4, 11, -9, -5, 3, Top::AlongX);
        let o = Plan { parts: vec![a, b, c], climbs: vec![(0, -1, 3), (1, 1, 6)], voids: vec![], work: (inner(&a), 0, LECTERN), beds: (inner(&b), 1, vec![Job::Stargazer, Job::Scribe, Job::Stargazer]), rooms: vec![(inner(&a), 0, &[SHELF, MAPTABLE, SHELF]), (inner(&a), 1, &[SHELF, CLOVER_DESK, SHELF]), (inner(&a), 2, &[SHELF, VASES, CHAIR]), (inner(&a), 3, &[TELESCOPE, SHELF]), (inner(&b), 0, &[IRON_COOKSTOVE, PANTRY_CUPBOARD, BARREL]), (inner(&b), 2, &[SHELF, SHELF, MAPTABLE, CHEST]), (inner(&b), 4, &[SHELF, STATUE, SHELF]), (inner(&b), 6, &[TELESCOPE, MAPTABLE, SHELF])] };
        self.raise(&mut k, &o);
        self.settle(&mut k, &o);
        // the gallery hangs: what is below it is open, with an arch at both ends
        for x in 5..=10 {
            for z in -9..=-5 {
                for y in -1..2 * k.s - 1 {
                    if y == -1 {
                        k.set(x, y, z, k.p.base);
                    } else {
                        let rib = (x == 5 || x == 10) && y >= 2 * k.s - 3;
                        k.set(x, y, z, if rib { k.p.trim } else { AIR });
                    }
                }
            }
        }
        for z in -8..=-6 {
            for y in 0..3 {
                k.set(4, y, z, k.p.wall);
                k.set(11, y, z, k.p.wall);
                k.set(4, k.s + y, z, k.p.wall);
                k.set(11, k.s + y, z, k.p.wall);
            }
        }
        k.fill([11, 0, -7], [11, 1, -7], AIR);
        k.goals.push([10, 0, -7]);
        for (cx, cz, q, y) in [(0, -6, 4, 4 * k.s), (16, -9, 5, 7 * k.s)] {
            k.thing(TELESCOPE, cx + 1, y, cz + 1, 3, 0);
            for z in -q..=q {
                for x in -q..=q {
                    for h in 0i32..=q {
                        let d = x * x + z * z + h * h;
                        if d <= q * q + q && d > (q - 1) * (q - 1) + q - 1 && !(x.abs() < 2 && z > 0 && h > 0) {
                            k.set(cx + x, y + h + 1, cz + z, k.p.roof);
                        }
                    }
                }
            }
            k.thing(FINIAL, cx, y + q + 2, cz, 3, 0);
        }
        k.done(1)
    }
    /// An oak older than the town, with the watch in its crown.
    fn watch_oak(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Guard);
        k.p.wall = LOG_OAK;
        k.p.upper = LOG_OAK;
        k.p.base = LOG_OAK;
        k.p.post = LOG_OAK;
        let a = Part::new(-4, 4, -9, -1, 5, Top::None);
        let o = Plan { parts: vec![a], climbs: vec![(0, 1, 5)], voids: vec![], work: (inner(&a), 0, MAPTABLE), beds: (inner(&a), 1, vec![Job::Guard, Job::Hunter]), rooms: vec![(inner(&a), 0, &[RACK, CHEST, BARREL]), (inner(&a), 1, &[CHEST]), (inner(&a), 2, &[SHELF, CRATE]), (inner(&a), 3, &[TABLE, CHAIR, RACK])] };
        self.raise(&mut k, &o);
        self.settle(&mut k, &o);
        let top = 5 * k.s;
        // roots, a platform, a hut on it, and leaves all around
        for i in 0..14 {
            let a = i as f64 * 0.4488;
            let (dx, dz) = (crate::exact::cos(a), crate::exact::sin(a));
            for d in 5..8 + (i & 1) {
                let (x, z) = ((dx * d as f64).round() as i32, -5 + (dz * d as f64).round() as i32);
                if z > -2 && x.abs() < 3 {
                    continue;
                }
                for y in -1..(9 - d) / 2 + (i & 1) {
                    if k.empty(x, y, z) {
                        k.set(x, y, z, LOG_OAK);
                    }
                }
            }
        }
        for z in -13i32..=3 {
            for x in -8i32..=8 {
                let d = x * x + (z + 5) * (z + 5);
                if d <= 66 && k.empty(x, top - 1, z) && !(x == 3 && (-6..=-3).contains(&z)) {
                    k.set(x, top - 1, z, P_OAK);
                }
                if (54..=66).contains(&d) && k.empty(x, top, z) {
                    k.set(x, top, z, sh(LOG_OAK, S_FENCE));
                }
            }
        }
        for (x, z) in [(-3, -8), (3, -8), (-3, -2), (3, -2)] {
            k.fill([x, top, z], [x, top + 2, z], LOG_OAK);
        }
        let v = k.p.roof;
        k.p.roof = P_PINE;
        k.spire(0, -5, 5, top + 3, 6, PENNANT);
        k.p.roof = v;
        k.thing(TELESCOPE, -1, top, -1, 3, 0);
        k.lamp(0, top + 2, -5);
        for i in 0..11 {
            let a = i as f64 * 2.4;
            let d = 7. + (i % 3) as f64;
            let (cx, cz, cy) = ((crate::exact::cos(a) * d) as i32, -5 + (crate::exact::sin(a) * d) as i32, top + 4 + i % 5);
            for z in -4i32..=4 {
                for y in -2i32..=3 {
                    for x in -4i32..=4 {
                        let low = cy + y < top + 3 && (cx + x).abs() < 9 && (cz + z + 5).abs() < 9;
                        if x * x + z * z + 2 * y * y < 17 && !low && k.get(cx + x, cy + y, cz + z) == -1 {
                            k.set(cx + x, cy + y, cz + z, L_OAK);
                        }
                    }
                }
            }
        }
        k.done(1)
    }
    /// Twin spires before a nave with buttresses.
    fn cathedral(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Scribe);
        k.p.wall = BR_STONE;
        k.p.upper = BR_STONE;
        let nave = Part::new(-6, 6, -36, -5, 3, Top::AlongZ);
        let front = Part::new(-5, 5, -9, -1, 4, Top::AlongZ);
        let (l, r) = (Part::new(-13, -5, -10, -1, 7, Top::None), Part::new(5, 13, -10, -1, 7, Top::None));
        let (al, ar) = (Part::new(-12, -5, -32, -9, 1, Top::Lean(1)), Part::new(5, 12, -32, -9, 1, Top::Lean(0)));
        let cross = Part::new(-14, 14, -29, -20, 3, Top::AlongX);
        let high = [-4, 4, -35, -10];
        let o = Plan { parts: vec![nave, front, l, r, al, ar, cross], climbs: vec![(2, -1, 6), (3, 1, 6)], voids: vec![(high, 1), (high, 2), ([-13, 13, -28, -21], 1), ([-13, 13, -28, -21], 2), ([-3, 3, -8, -2], 2)], work: ([-4, 4, -35, -31], 0, LECTERN), beds: (inner(&r), 1, vec![Job::Scribe, Job::Candlemaker, Job::Bard]), rooms: vec![(inner(&l), 0, &[CANDLES, STATUE, SAINT_RELIQUARY]), (inner(&r), 0, &[CANDLES, STATUE, TITHE_COFFER]), (inner(&r), 1, &[CHEST, SHELF]), (inner(&l), 1, &[SHELF, SHELF, CLOVER_DESK]), (inner(&l), 3, &[SHELF, CHEST]), (inner(&r), 3, &[CRATE, CANDLES]), ([-11, -6, -31, -11], 0, &[CANDLES, STATUE, COFFIN, CANDLES, STATUE, COFFIN]), ([6, 11, -31, -11], 0, &[CANDLES, STATUE, COFFIN, CANDLES, STATUE])] };
        self.raise(&mut k, &o);
        k.put(ALTAR, 0, 0, -31, 3);
        for x in [-2, 2] {
            k.thing(CANDLES, x, 0, -31, 3, 0);
        }
        k.pews([-3, 3, -26, -11], 0, VIGIL_KNEELER);
        k.pillars([-5, 5, -34, -10], 0, 10, 4);
        for z in (-32..-9).step_by(6) {
            k.lamp(0, 9, z);
        }
        self.settle(&mut k, &o);
        // lancets of coloured glass in the high wall, a rose over the door
        for z in (-33..-10).step_by(3) {
            if (-30..=-19).contains(&z) {
                continue;
            }
            for x in [-6, 6] {
                for y in 6..=9 {
                    k.set(x, y, z, k.f.form(m::STAINED_GLASS, S_PANEL_Z));
                }
            }
        }
        for y in -2i32..=2 {
            for x in -2i32..=2 {
                if x * x + y * y < 6 {
                    k.set(x, 11 + y, -1, k.f.form(m::STAINED_GLASS, S_PANEL_X));
                }
            }
        }
        for z in (-31..-10).step_by(5) {
            for s in [-1, 1] {
                if (-30..=-19).contains(&z) {
                    continue;
                }
                for y in -1..7 {
                    k.set(13 * s, y, z, m::GOTHIC_ASHLAR);
                }
                for i in 0..6 {
                    let v = sh(BR_SLATE, S_SLOPE + i32::from(s > 0));
                    k.set((12 - i) * s, 7 + i, z, v);
                    k.set((12 - i) * s, 6 + i, z, BR_STONE);
                }
            }
        }
        for s in [-1, 1] {
            let y = 7 * k.s;
            k.belfry(9 * s, -5, 4, y, 4);
            k.spire(9 * s, -5, 5, y + 5, 15, FINIAL);
            for (x, z) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
                k.fill([9 * s + x, y + 5, -5 + z], [9 * s + x, y + 7, -5 + z], BR_SLATE);
                k.thing(FINIAL, 9 * s + x, y + 8, -5 + z, 3, 0);
            }
        }
        k.done(1)
    }
    /// A light over the harbour with the keeper's house at its foot.
    fn beacon(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Fisher);
        k.p.wall = m::COASTAL_LIMESTONE;
        k.p.upper = PLASTER;
        let a = Part::new(-4, 4, -10, -1, 8, Top::Flat);
        let b = Part::new(4, 13, -9, -2, 2, Top::AlongX);
        let o = Plan { parts: vec![a, b], climbs: vec![(0, -1, 7)], voids: vec![], work: (inner(&a), 0, MAPTABLE), beds: (inner(&b), 1, vec![Job::Fisher, Job::Guard, Job::Villager]), rooms: vec![(inner(&a), 0, &[BARREL, CRATE, CRATE]), (inner(&b), 0, &[IRON_COOKSTOVE, TABLE, CHAIR, FISHRACK, BARREL]), (inner(&b), 1, &[CHEST, VESPER_WARDROBE]), (inner(&a), 2, &[CRATE, BARREL]), (inner(&a), 4, &[SHELF, CHAIR]), (inner(&a), 6, &[BARREL, BARREL, TELESCOPE])] };
        self.raise(&mut k, &o);
        self.settle(&mut k, &o);
        for y in 0..8 * k.s {
            if (y / 4) & 1 == 1 {
                for z in -10..=-1 {
                    for x in -4..=4 {
                        if matches!(k.get(x, y, z) & 255, PLASTER) {
                            k.set(x, y, z, BR_CLAY);
                        }
                    }
                }
            }
        }
        let y = 8 * k.s;
        // the lantern room
        for z in -8i32..=-3 {
            for x in -2i32..=2 {
                let rim = x.abs() == 2 || z == -8 || z == -3;
                for h in 0..4 {
                    let v = if rim && x.abs() == 2 && (z == -8 || z == -3) { k.p.post } else if rim { if h == 0 { k.p.base } else { GLASS } } else { AIR };
                    k.set(x, y + h, z, v);
                }
            }
        }
        for (x, z) in [(0, -5), (0, -6), (-1, -5), (1, -6)] {
            k.set(x, y, z, LAMP);
            k.set(x, y + 1, z, LAMP);
        }
        k.p.roof = ROOF_RED;
        k.spire(0, -5, 4, y + 4, 6, VANE);
        k.done(1)
    }
    /// Roof over roof, each with its bell.
    fn bell_hall(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Bard);
        let a = Part::new(-9, 9, -19, -1, 1, Top::Hip);
        let b = Part::new(-7, 7, -17, -3, 3, Top::Hip);
        let c = Part::new(-4, 4, -14, -6, 7, Top::Hip);
        let o = Plan { parts: vec![a, b, c], climbs: vec![(2, 1, 6)], voids: vec![], work: ([-3, 3, -18, -14], 0, BELL), beds: ([-6, -5, -16, -4], 1, vec![Job::Bard, Job::Scribe, Job::Guard]), rooms: vec![(inner(&a), 0, &[INGLENOOK_HEARTH, SHELF, HARP, CHAIR, STATUE, CHAIR, STATUE, BARREL]), ([-6, 6, -16, -4], 1, &[CHEST, SHELF, CHEST]), ([-6, 6, -16, -4], 2, &[SHELF, CRATE, LECTERN, SHELF]), (inner(&c), 4, &[CRATE, BARREL]), (inner(&c), 6, &[BELL, TELESCOPE])] };
        self.raise(&mut k, &o);
        k.pillars([-5, 5, -15, -4], 0, 2, 4);
        self.settle(&mut k, &o);
        let [x, y, z] = k.peak();
        k.belfry(x, z, 1, y + 1, 2);
        k.spire(x, z, 2, y + 4, 5, FINIAL);
        k.done(1)
    }

    // ------------------------------------------------------------ the second sight
    fn second(&self, seed: i64) -> House {
        match self.folk {
            GREENWAKE => self.court(seed, true),
            STARFALL => self.crescent(seed),
            THORNWATCH => self.lantern_gate(seed),
            ASHENVEIL => self.court(seed, false),
            BLACKHARBOR => self.exchange(seed),
            _ => self.covered_bridge(seed),
        }
    }
    /// A garden inside a covered walk: flowers for some, graves for others.
    fn court(&self, seed: i64, flowers: bool) -> House {
        let mut k = self.kit(seed, if flowers { Job::Florist } else { Job::Scribe });
        let back = Part::new(-9, 9, -24, -16, 2, Top::AlongX);
        let o = Plan { parts: vec![back], climbs: vec![(0, 1, 1)], voids: vec![], work: (inner(&back), 0, if flowers { TABLE } else { LECTERN }), beds: (inner(&back), 1, vec![if flowers { Job::Florist } else { Job::Scribe }, Job::Villager]), rooms: vec![(inner(&back), 0, if flowers { &[FLOWERBOX, SHRUB, VASES, FLOWERBOX, IRON_COOKSTOVE, SHRUB] } else { &[SHELF, SHELF, COFFIN, CANDLES, SHELF, IRON_COOKSTOVE] }), (inner(&back), 1, &[CHEST, SHELF, VESPER_WARDROBE])] };
        k.parts = o.parts.clone();
        k.shell();
        k.climb(&back, 1, 1);
        k.door(0, -16, 3);
        k.windows();
        let (a, n, id) = o.work;
        k.station(a, n, id);
        self.settle(&mut k, &o);
        let post = k.sh(k.p.fence, S_PILLAR);
        for z in -15i32..=-1 {
            for x in -9i32..=9 {
                let e = (9 - x.abs()).min(-1 - z).min(z + 15);
                let walk = e < 3 || x.abs() < 1 && z > -8 || z == -8;
                k.set(x, -1, z, if walk { k.p.base } else { GRASS | PLACED });
                if e == 0 && (x + z) % 3 == 0 && x.abs() > 1 || e == 2 && (x + z) % 4 == 0 && x.abs() > 1 {
                    k.fill([x, 0, z], [x, 2, z], post);
                }
                if e < 3 && x.abs() > 1 {
                    let v = k.sh(k.p.roof, if e == 0 { S_SLAB } else if e == 1 { S_SLAB_TOP } else { S_SLAB });
                    k.set(x, if e < 2 { 3 } else { 4 }, z, v);
                } else if !walk {
                    if flowers {
                        let id = k.any(&[FL_RED, FL_WHITE, FL_BLUE, FL_YELLOW, HEATHER, FERN]);
                        k.set(x, 0, z, id);
                    } else if (x + 20) % 3 == 0 && z % 3 == 0 {
                        k.set(x, 0, z, sh(BR_STONE, S_PANEL_X));
                        k.set(x, 0, z + 1, FERN);
                    }
                }
            }
        }
        k.thing(if flowers { WISHING_WELL } else { STATUE }, 0, 0, -8, 3, 0);
        k.done(1)
    }
    /// A pale arcade bent around a stage under the sky.
    fn crescent(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Bard);
        let a = Part::new(-5, 5, -22, -14, 2, Top::Hip);
        let b = Part::new(4, 13, -20, -13, 1, Top::Flat);
        let c = Part::new(-13, -4, -20, -13, 1, Top::Flat);
        let (d, e) = (Part::new(-17, -11, -17, -7, 1, Top::Flat), Part::new(11, 17, -17, -7, 1, Top::Flat));
        let o = Plan { parts: vec![a, b, c, d, e], climbs: vec![(0, 1, 1)], voids: vec![], work: (inner(&a), 0, HARP), beds: (inner(&a), 1, vec![Job::Bard, Job::Painter]), rooms: vec![(inner(&b), 0, &[EASEL, STATUE, SHELF]), (inner(&c), 0, &[SHELF, HARP, CHAIR]), (inner(&d), 0, &[IRON_COOKSTOVE, TABLE, CHAIR]), (inner(&e), 0, &[STATUE, VASES, CHEST]), (inner(&a), 1, &[CHEST, SHELF])] };
        k.parts = o.parts.clone();
        k.shell();
        k.climb(&a, 1, 1);
        k.door(0, -14, 3);
        k.windows();
        k.station(inner(&a), 0, HARP);
        self.settle(&mut k, &o);
        for z in -13..=-1 {
            for x in -10i32..=10 {
                let d = x * x + (z + 12) * (z + 12);
                if d < 118 {
                    k.set(x, -1, z, if (x + z) & 1 == 0 { k.p.base } else { m::MARKET_HERRINGBONE });
                    if (60..74).contains(&d) && x.abs() > 2 {
                        k.set(x, 0, z, sh(MARBLE, S_STAIR + 3));
                    }
                }
            }
        }
        for x in [-10, -7, 7, 10] {
            k.fill([x, 0, -12], [x, 3, -12], sh(MARBLE, S_PILLAR));
            k.set(x, 4, -12, LANTERN);
        }
        k.done(1)
    }
    /// A gate that is never shut, with a lantern over it for every family.
    fn lantern_gate(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Candlemaker);
        let a = Part::new(-10, -3, -10, -2, 4, Top::Hip);
        let b = Part::new(3, 9, -9, -2, 3, Top::Hip);
        let o = Plan { parts: vec![a, b], climbs: vec![(0, -1, 3)], voids: vec![], work: (inner(&a), 0, CAULDRON), beds: (inner(&a), 1, vec![Job::Candlemaker, Job::Guard]), rooms: vec![(inner(&a), 0, &[CANDLES, BARREL, CANDLES]), (inner(&b), 0, &[CANDLES, CRATE, BARREL, SHELF]), (inner(&a), 1, &[CHEST]), (inner(&a), 2, &[CANDLES, SHELF]), (inner(&a), 3, &[CRATE, RACK])] };
        k.parts = o.parts.clone();
        k.shell();
        k.climb(&a, -1, 3);
        // both towers open into the passage
        k.door(-3, -5, 1);
        k.door(3, -5, 0);
        k.goals.extend([[-4, 0, -5], [4, 0, -5]]);
        k.windows();
        k.station(inner(&a), 0, CAULDRON);
        self.settle(&mut k, &o);
        for z in -8..=-3 {
            for x in -2i32..=2 {
                k.set(x, -1, z, k.p.base);
                k.set(x, 7, z, k.p.floor);
                k.set(x, 6 - i32::from(x.abs() == 2), z, k.p.post);
                if z == -8 || z == -3 {
                    k.set(x, 8, z, sh(LOG_OAK, S_FENCE));
                }
            }
            if z & 1 == 0 {
                k.set(-1, 5, z, LANTERN);
                k.set(1, 5, z, LANTERN);
            }
        }
        k.done(1)
    }
    /// A bridge with a roof, over the frozen brook that the town dug around its court.
    fn covered_bridge(&self, seed: i64) -> House {
        let mut k = self.kit(seed, Job::Carpenter);
        let a = Part::new(-6, 6, -28, -20, 2, Top::AlongX);
        let o = Plan { parts: vec![a], climbs: vec![(0, 1, 1)], voids: vec![], work: (inner(&a), 0, BENCH), beds: (inner(&a), 1, vec![Job::Carpenter, Job::Villager]), rooms: vec![(inner(&a), 0, &[IRON_COOKSTOVE, LOGPILE, TABLE, CHAIR, CRATE]), (inner(&a), 1, &[CHEST, SHELF])] };
        k.parts = o.parts.clone();
        k.shell();
        k.climb(&a, 1, 1);
        k.door(0, -20, 3);
        k.windows();
        k.station(inner(&a), 0, BENCH);
        self.settle(&mut k, &o);
        for z in -16..=-5 {
            for x in -9..=9 {
                if (-14..=-7).contains(&z) {
                    k.set(x, -1, z, if x.abs() > 2 { ICE | PLACED } else { AIR });
                    k.set(x, -2, z, k.p.base);
                } else {
                    k.set(x, -1, z, k.p.base);
                }
            }
        }
        for z in -19..=-1 {
            for x in -2i32..=2 {
                k.set(x, -1, z, k.p.floor);
                let q = 3 - x.abs();
                if (-17..=-4).contains(&z) {
                    if x.abs() == 2 {
                        k.set(x, 0, z, sh(LOG_PINE, S_FENCE));
                        k.set(x, 1, z, if z % 4 == 0 { LOG_PINE } else { AIR });
                        k.set(x, 2, z, LOG_PINE);
                    }
                    let v = if q == 3 { S_SLAB } else if x < 0 { S_SLOPE } else { S_SLOPE + 1 };
                    let v = k.sh(k.p.roof, v);
                    k.set(x, 2 + q, z, v);
                    if q == 1 {
                        let e = k.sh(k.p.roof, S_SLAB);
                        k.set(x + x.signum(), 3, z, e);
                    }
                    if x == 0 && z % 5 == 0 {
                        k.set(0, 3, z, LANTERN);
                    }
                }
            }
        }
        k.done(1)
    }
    /// A gatehouse nineteen blocks high, for the walls of a large town: two towers and a room over the road.
    pub fn stall(&self, seed: i64, job: Job) -> House {
        let mut k = self.kit(seed, job);
        let p = palette(self.folk, &mut k.r);
        let post = k.sh(p.fence, S_FENCE);
        for (x, z) in [(-2, -1), (2, -1), (-2, -4), (2, -4)] {
            k.fill([x, 0, z], [x, 2, z], post);
        }
        let wool = [WOOL_RED, WOOL_BLUE, WOOL_GOLD][k.r.index(3) as usize];
        for z in -4..=-1 {
            for x in -2i32..=2 {
                k.set(x, 3, z, sh(if x & 1 == 0 { wool } else { WOOL }, S_SLAB));
            }
        }
        for x in -1..=1 {
            k.put(if x == 0 { TABLE } else { GOODS }, x, 0, -2, 3);
        }
        k.put(CRATE, -1, 0, -4, 3);
        k.set(1, 2, -3, LANTERN);
        k.h.work = Some([0, 0, -3, 3]);
        k.done(0)
    }
}
fn at_sign() -> i32 {
    AIR
}
