#[allow(unused_imports)]
use crate::prelude::*;

/// Buildings that stand alone in the land, far from any village: castles that are lived in and castles that have fallen, watchtowers with
/// a view, lighthouses, wayside inns, mills with their fields, houses inside mushrooms, tea houses and stepped shrines. Each one has a
/// reason to be there and somebody, or something, that keeps it. The origin of a drawing is the middle, its first free layer is y = 0,
/// and its front looks to +z until it is turned to where the land is open.
#[derive(Default)]
#[repr(C)]
pub struct Place {
    /// Tells it from all others, see Minds.
    pub number: Fin<i64>,
    pub site: Fin<Ref<Site>>,
    /// The first free layer inside.
    pub top: Fin<i32>,
    /// x, y, z of the best chest, of something to read, and of the telescope.
    pub chest: Var<Arr<i32>>,
    pub book: Var<Arr<i32>>,
    pub scope: Var<Arr<i32>>,
    /// The way in on the grass, the foot of the waterfall, and where people meet: only in Deepwell.
    pub gate: Var<Arr<i32>>,
    pub fall: Var<Arr<f64>>,
    pub spots: Fin<List<Arr<f64>>>,
    pub gate0: Var<Arr<i32>>,
    pub fall0: Var<Arr<f64>>,
    pub spots0: Fin<List<Arr<f64>>>,
    pub page: Var<Str>,
    /// The numbers its words were made from.
    pub told: Var<Arr<i32>>,
    /// Where its people or its foes stand: x, y, z, the way they look.
    pub foes: Fin<List<Arr<f64>>>,
    /// Seat of the lord or lady, or null.
    pub seat: Var<Arr<f64>>,
    /// How good the loot is.
    pub level: Fin<f64>,
    /// How many houses of a forsaken village found ground to stand on.
    pub houses: Var<i32>,
    pub g: Fin<Ref<Gen>>,
    pub r: Fin<Ref<noise::Rng>>,
    pub rnd: Fin<Random>,
    pub b: Fin<Ref<Blueprint>>,
    /// What stands on the grass above the lizard folk, and how high over their lowest floor that is.
    pub arch: Var<Ref<Blueprint>>,
    pub arch_y: Var<i32>,
    pub folk: Fin<List<Arr<i32>>>,
    pub f: Var<Ref<gen_::Feature>>,
    pub stone: Var<i32>,
    pub base: Var<i32>,
    pub trim: Var<i32>,
    pub roof: Var<i32>,
    pub beam: Var<i32>,
    pub dye_a: Var<i32>,
    pub dye_b: Var<i32>,
    pub chest0: Var<Arr<i32>>,
    pub book0: Var<Arr<i32>>,
    pub scope0: Var<Arr<i32>>,
    pub seat0: Var<Arr<f64>>,
    pub foes0: Fin<List<Arr<f64>>>,
}
impl rt::Obj for Place {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 339, name: "hp.Place", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.site, to);
        rt::cycles::see(&self.chest, to);
        rt::cycles::see(&self.book, to);
        rt::cycles::see(&self.scope, to);
        rt::cycles::see(&self.gate, to);
        rt::cycles::see(&self.fall, to);
        rt::cycles::see(&self.spots, to);
        rt::cycles::see(&self.gate0, to);
        rt::cycles::see(&self.fall0, to);
        rt::cycles::see(&self.spots0, to);
        rt::cycles::see(&self.told, to);
        rt::cycles::see(&self.foes, to);
        rt::cycles::see(&self.seat, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.arch, to);
        rt::cycles::see(&self.folk, to);
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.chest0, to);
        rt::cycles::see(&self.book0, to);
        rt::cycles::see(&self.scope0, to);
        rt::cycles::see(&self.seat0, to);
        rt::cycles::see(&self.foes0, to);
    }
}
#[allow(dead_code)]
impl Place {
    pub const CELL: i32 = 620;
    // ------------------------------------------------------------ castles
    pub const A: i32 = 18;
    // ------------------------------------------------------------ the plan
    pub fn new(g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) -> Ref<Place> {
        let it = Ref::<Place>::alloc(); it.construct(g, s, f); it
    }
    pub fn construct(&self, g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) {
        Fin::init(&self.number, Minds::number());
        Fin::init(&self.spots, List::new());
        Fin::init(&self.spots0, List::new());
        self.page.set(s!(""));
        self.told.set(Arr::<i32>::new(0));
        Fin::init(&self.foes, List::new());
        Fin::init(&self.b, Blueprint::new(&s!("place")));
        Fin::init(&self.folk, List::new());
        Fin::init(&self.foes0, List::new());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.site, s.clone());
        self.f.set(f.clone());
        Fin::init(&self.r, noise::Rng::new(s.seed.get() * 13 + 5));
        Fin::init(&self.rnd, Random::new(s.seed.get() as i64 * 77));
        Fin::init(&self.top, s.y.get() + 1);
        f.x.set(s.x.get());
        f.y.set(s.y.get());
        f.z.set(s.z.get());
        f.place.set(me(self));
        f.keep_clear.set((s.type_.get().reach.get() + (match s.type_.get() {
            Type::CASTLE | Type::FALLEN | Type::FORSAKEN => { 1 }
            Type::LIGHT => { 12 }
            Type::WATCH => { 7 }
            Type::SHROOM => { 6 }
            _ => { if !s.type_.get().lord.get().is_null() { 8 } else { 3 } }
        })) as f64);
        Fin::init(&self.level, Place::level(s.type_.get()));
        self.dye_a.set(Props::dye(s.state.peek().a.get()));
        self.dye_b.set(Props::dye(s.state.peek().b.get()));
        if s.type_.get() == Type::DEEPWELL {
            // nothing of it but the arch is part of the land: what is drawn replaces the rock, block by block
            f.keep_clear.set(9.);
            self.arch.set(Blueprint::new(&s!("arch")));
            Deepwell::set_draw(&me(self));
            for c in self.b.rotated(s.turns.get()).cells.iter() {
                let id: i32 = c[3] & 255;
                if Props::hangs(id) || Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32
                    || Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 { f.add(s.x.get() + c[0], self.top.get() + c[1], s.z.get() + c[2], Blocks::AIR,
                    0); }
                // such things only ever take the place of air
                f.add(s.x.get() + c[0], self.top.get() + c[1], s.z.get() + c[2], c[3], 0);
            }
            g.stamp(f, self.arch.peek(), s.x.get(), self.top.get() + self.arch_y.get(), s.z.get(), s.turns.get());
            self.finish();
            f.x.set(self.gate.peek()[0]);
            f.z.set(self.gate.peek()[2]);
            f.y.set(self.gate.peek()[1]);
            return;
        }
        let m: Arr<i32> = match s.bio.get() {
            4 | 5 | Gen::BADLANDS => { arr![Blocks::BR_SAND, Blocks::BR_CLAY, Blocks::BR_CLAY, Blocks::ROOF_TEAL, Blocks::P_PALM] }
            7 | 8 | 9 | Gen::MOOR => { arr![Blocks::BR_STONE, Blocks::BR_SLATE, Blocks::BR_SLATE, Blocks::ROOF_BLUE, Blocks::LOG_PINE] }
            3 | Gen::GLADE => { arr![Blocks::MARBLE, Blocks::BR_STONE, Blocks::BR_SLATE, Blocks::ROOF_BLUE, Blocks::LOG_CHERRY] }
            1 | 6 | Gen::ELDER | Gen::MARSH => { arr![Blocks::BR_STONE, Blocks::BR_MOSSY, Blocks::COBBLE, Blocks::ROOF_TEAL, Blocks::LOG_OAK] }
            _ => {
                arr![Blocks::BR_STONE, Blocks::COBBLE, Blocks::BR_SLATE, if self.r.next() < 0.5 { Blocks::ROOF_RED } else { Blocks::ROOF_BLUE },
                    Blocks::LOG_OAK]
            }
        };
        self.stone.set(m[0]);
        self.base.set(m[1]);
        self.trim.set(m[2]);
        self.roof.set(m[3]);
        self.beam.set(m[4]);
        match s.type_.get() {
            Type::CASTLE | Type::FALLEN => { self.castle(); }
            Type::WATCH => { self.watch(); }
            Type::LIGHT => { self.light(); }
            Type::FARM => { self.farm(); }
            Type::INN => { self.inn(); }
            Type::SHROOM => { self.shroom(); }
            Type::VILLA => { self.villa(); }
            Type::SHRINE => { self.shrine(); }
            Type::FORSAKEN => { Forsaken::draw(&me(self), f); }
            _ => { Lair::set_draw(&me(self)); }
        }
        if s.type_.get() == Type::FALLEN { self.fall(); }
        self.clearing();
        g.stamp(f, &self.b, s.x.get(), self.top.get(), s.z.get(), s.turns.get());
        self.finish();
    }
    /// The same building as Rust planned it: Place.numbers in build/place.rs.
    pub fn new_3(g: &Ref<Gen>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) -> Ref<Place> {
        let it = Ref::<Place>::alloc(); it.construct_3(g, f, n); it
    }
    pub fn construct_3(&self, g: &Ref<Gen>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) {
        Fin::init(&self.number, Minds::number());
        Fin::init(&self.spots, List::new());
        Fin::init(&self.spots0, List::new());
        self.page.set(s!(""));
        self.told.set(Arr::<i32>::new(0));
        Fin::init(&self.foes, List::new());
        Fin::init(&self.b, Blueprint::new(&s!("place")));
        Fin::init(&self.folk, List::new());
        Fin::init(&self.foes0, List::new());
        Fin::init(&self.g, g.clone());
        self.f.set(f.clone());
        f.place.set(me(self));
        let s: Ref<Site> = { Fin::init(&self.site, Site::new()); self.site.clone() };
        s.x.set(n.i());
        s.y.set(n.i());
        s.z.set(n.i());
        s.seed.set(n.i());
        s.bio.set(n.i());
        s.turns.set(n.i());
        s.type_.set(Type::values()[n.i()]);
        s.key.set(Chunk::key(s.x.get(), s.z.get()));
        s.name.set(Place::title(s.type_.get(), &n.set_i(4)));
        s.state.set(g.S.planet.state(s.x.get() as f64, s.z.get() as f64, &Arr::NULL));
        Fin::init(&self.r, Ref::NULL);
        Fin::init(&self.rnd, Random::NULL);
        Fin::init(&self.top, s.y.get() + 1);
        Fin::init(&self.level, Place::level(s.type_.get()));
        self.chest.set(n.mark());
        self.book.set(n.mark());
        self.scope.set(n.mark());
        self.gate.set(n.mark());
        self.seat.set(n.seat());
        self.fall.set(n.seat());
        for k in (1..=n.i()).rev() { self.spots.add(n.set_d(4)); }
        for k in (1..=n.i()).rev() { self.foes.add(n.set_d(4)); }
        self.words(&n.set_i(n.i()));
        self.houses.set(n.i());
    }
    // ------------------------------------------------------------ where
    pub fn find(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        if g.N.hash(gx, gz, 770) > 0.90 { return Ref::NULL; }
        let r: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 771) * 4e9) as i64 as i32);
        let c: Ref<gen_::Col> = gen_::Col::new();
        let mut best: Ref<Site> = Ref::NULL;
        let mut bs: f64 = 1e9;
        for i in 0..16 {
            let x: i32 = ((gx as f64 + 0.1 + 0.8 * r.next()) * Place::CELL as f64) as i32;
            let z: i32 = ((gz as f64 + 0.1 + 0.8 * r.next()) * Place::CELL as f64) as i32;
            let roll: f64 = r.next();
            let luck: f64 = r.next();
            let h: f64 = g.column(x as f64 + 0.5, z as f64 + 0.5, &c).h.get();
            if h < Blocks::SEA as f64 + 3.5 || x * x + z * z < 120 * 120 || h > (Blocks::SEA + 190) as f64 { continue; }
            let bio: i32 = c.bio.get();
            let mm: f64 = c.mm.get();
            let edge: f64 = c.edge.get();
            let coast: bool = c.land.get() < 0.995 && h < (Blocks::SEA + 26) as f64;
            let t: Type = if coast && roll < 0.75 { Type::LIGHT } else if luck < 0.17 { if roll < 0.56 { Type::CASTLE } else { Type::FALLEN } } else if g.S.wilds.get() && luck < 0.205 && mm < 0.08 { Type::FORSAKEN } else if mm > 0.12 { if roll < 0.72 { Type::WATCH } else { Type::SHRINE } } else {
                match bio {
                    0 | 5 | Gen::FIELDS | 2 => {
                        if roll < 0.36 { Type::FARM } else if roll < 0.62 { Type::INN } else if roll < 0.84 { Type::WATCH } else { Type::SHRINE }
                    }
                    3 | Gen::GLADE => { if roll < 0.52 { Type::VILLA } else if roll < 0.74 { Type::SHROOM } else { Type::INN } }
                    1 | Gen::ELDER | Gen::MARSH => { if roll < 0.5 { Type::SHROOM } else if roll < 0.8 { Type::SHRINE } else { Type::WATCH } }
                    4 | 6 | Gen::BADLANDS => { if roll < 0.55 { Type::SHRINE } else if roll < 0.82 { Type::WATCH } else { Type::INN } }
                    _ => { if roll < 0.42 { Type::WATCH } else if roll < 0.72 { Type::INN } else { Type::SHRINE } }
                }
            };
            if edge < t.reach.get() as f64 * 0.8 + 5. || g.near_site(x as f64, z as f64, (t.reach.get() + 34) as f64) { continue; }
            let mut lo: f64 = h;
            let mut hi: f64 = h;
            for k in 0..12 {
                {
                    let mut q: f64 = 0.5;
                    while q <= 1. {
                        let v: f64 = g.column(x as f64 + hpcore::exact::cos(k as f64 * 0.5236) * t.reach.get() as f64 * q, z as f64
                            + hpcore::exact::sin(k as f64 * 0.5236) * t.reach.get() as f64 * q, &c).h.get();
                        lo = min(lo, v);
                        hi = max(hi, v);
                        q += 0.5;
                    }
                }
            }
            let rough: f64 = (hi - lo) / t.rough.get();
            if lo < Blocks::SEA as f64 + 1.4 || rough > 1.9 || !g.doors_near(x as f64, z as f64, (t.reach.get() + 26) as f64).is_empty() { continue; }
            let mut near: bool = false;
            for q in g.chasms_near(x as f64, z as f64, (t.reach.get() + 70) as f64).iter() { near |= hypot(q[0] - x as f64, q[1] - z as f64) < q[2]
                + t.reach.get() as f64 + 12.; }
            if near { continue; }
            let score: f64 = rough + i as f64 * 0.05 + (match t {
                Type::CASTLE | Type::FALLEN => { -1. }
                Type::LIGHT => { -0.7 }
                Type::WATCH => { 0.75 }
                Type::SHRINE => { 0.05 }
                Type::SHROOM => { -0.1 }
                _ => { -0.75 }
            });
            if score >= bs { continue; }
            bs = score;
            let s: Ref<Site> = { best = Site::new(); best.clone() };
            s.x.set(x);
            s.z.set(z);
            s.type_.set(t);
            s.bio.set(bio);
            s.y.set(((lo + hi) * 0.25 + h * 0.5 - 0.5).floor() as i32);
            s.key.set(Chunk::key(x, z));
        }
        if best.is_null() { return Ref::NULL; }
        let s: Ref<Site> = best.clone();
        s.seed.set((r.next() * 4e9) as i64 as i32);
        let q: Ref<noise::Rng> = noise::Rng::new(s.seed.get());
        s.state.set(g.S.planet.state(s.x.get() as f64, s.z.get() as f64, &Arr::NULL));
        let w: Arr<i32> = arr![q.set_next(Town::st().FIRST.len()), q.set_next(Mob::st().NAMES.len()), 0, 0];
        Place::turn(g, &s, &c);
        if s.type_.get() == Type::FORSAKEN { w.set(2, q.set_next(4)); } else if s.type_.get().castle() { w.set(2,
            q.set_next(5)); } else if s.type_.get() == Type::INN {
            w.set(2, q.set_next(6));
            w.set(3, q.set_next(7));
        }
        s.name.set(Place::title(s.type_.get(), &w));
        s
    }
    /// The name of a building from the numbers that were drawn for it.
    pub fn title(t: Type, w: &Arr<i32>) -> Str {
        if t.names.len() > 1 { return t.names[w[0]].replace(&s!("%"), &Town::st().FIRST[w[1]].clone()); }
        let n: Str = Town::st().FIRST[w[0]].clone();
        let who: Str = Mob::st().NAMES[w[1]].clone();
        match t {
            Type::FORSAKEN => { cat!("Old ", n, arr![s!("stead"), s!("by"), s!("ham"), s!("croft")][w[2]].clone()) }
            Type::CASTLE | Type::FALLEN => { cat!(n, arr![s!("hold"), s!("keep"), s!("watch"), s!("crown"), s!("mount")][w[2]].clone()) }
            Type::WATCH => { cat!(n, " Watch") }
            Type::LIGHT => { cat!("The ", n, " Light") }
            Type::FARM => { cat!(n, " Mill") }
            Type::INN => {
                cat!("The ", arr![s!("Merry"), s!("Golden"), s!("Sleepy"), s!("Crooked"), s!("Silver"), s!("Hungry")][w[2]].clone(), " ", arr![s!("Fox"),
                    s!("Heron"), s!("Kettle"), s!("Lantern"), s!("Badger"), s!("Wheel"), s!("Goose")][w[3]].clone())
            }
            Type::SHROOM => { cat!(who, "'s Cap") }
            Type::VILLA => { cat!("House of the ", n) }
            Type::SHRINE => { cat!("Steps of ", who) }
            _ => { n.clone() }
        }
    }
    pub fn turn(g: &Ref<Gen>, s: &Ref<Site>, c: &Ref<gen_::Col>) {
        // the front looks down the slope
        let mut low: f64 = 1e9;
        for k in 0..4 {
            let d: Arr<i32> = arr![arr![0, 1], arr![1, 0], arr![0, -1], arr![-1, 0]][k].clone();
            let v: f64 = g.column((s.x.get() + d[0] * (s.type_.get().reach.get() + 6)) as f64, (s.z.get() + d[1] * (s.type_.get().reach.get() + 6)) as f64,
                c).h.get();
            if v < low && v > Blocks::SEA as f64 + 1.5 {
                low = v;
                s.turns.set(Place::turns_to(d[0], d[1]));
            }
        }
    }
    /// How often a drawing that looks to +z has to be turned to look that way.
    pub fn turns_to(dx: i32, dz: i32) -> i32 {
        let mut x: i32 = 0;
        let mut z: i32 = 1;
        let mut t: i32 = 0;
        while x != dx || z != dz {
            let n: i32 = -z;
            z = x;
            x = n;
            t += 1;
        }
        t
    }
    /// What stands in the book, from the numbers that were drawn for it.
    pub fn words(&self, q: &Arr<i32>) {
        self.told.set(q.clone());
        let who: Str = if q.len() > 0 { Mob::st().NAMES[q[0]].clone() } else { s!("") };
        let other: Str = if self.site.type_.get().castle() || self.site.type_.get() == Type::FORSAKEN { Mob::st().NAMES[q[1]].clone() } else { s!("") };
        self.page.set(match self.site.type_.get() {
            Type::FALLEN => {
                cat!("From the last pages of ", who, ", castellan of ", self.site.name.get(), ": The enemy never came. We waited for them ", q[3],
                    " winters, on half bread, and in the end we were what the villages were afraid of.\nI gave the order to shut the gate, and I never gave the order to open it. Nobody asked me to. That is the part I think about.\nWhoever reads this: relieve me. That is all a guard ever wants to hear. Somebody has to come and say that the watch is over.")
            }
            Type::CASTLE => {
                cat!("The book of ", self.site.name.get(), ", kept for ", q[2], " years: Built by ", who,
                    " after the long winter, so that nobody would have to walk further than one day to find a wall and a fire.\nEvery lord and lady since has written one line here. Most write about the roof. ", other, " wrote: a castle is only a very large door, and what counts is for whom you open it.")
            }
            Type::SHRINE => {
                cat!("Cut into the stone: ", who, " built one step for every year without war. There are ", q[1],
                    " steps.\nThen, in a smaller hand: We left room above for more. Please go on where we stopped.\nAnd below, scratched with a knife: nobody did. But somebody comes every year and pulls the weeds from the stairs, and it is not us.")
            }
            Type::FORSAKEN => {
                match q[2] {
                    0 => {
                        cat!("The well gave sand on the ninth day of summer. ", who,
                            " dug for a week and found a dry stair going down, and nobody wanted to know where it led.\nWe are going to the river. If you are thirsty, so were we.")
                    }
                    1 => {
                        cat!("They came three winters in a row. The first winter we fought. The second we paid. This winter there is nothing left to pay with, and ", who, " says a door is only wood.\nTake what you need from my house. Somebody should.")
                    }
                    2 => {
                        cat!("The last to leave shuts the gate, that was the rule. But ", who, " would not go without ", other, ", and ", other,
                            " would not go without the goat.\nSo nobody shut the gate. I hope the goat is well.")
                    }
                    _ => {
                        cat!("They are founding a great town a few days from here, with ring roads and every trade there is. ", who,
                            " went first, to look. Then the baker went. You cannot keep a village without a baker.\nWe were happy here. Please do not think it was a sad place.")
                    }
                }
            }
            Type::DEEPWELL => {
                s!("Five stones, five hands.\nThe mason's is black, the tender's is alive, the keeper's is wet, the potter's is warm. The fifth is mine, and it is only a stone that has listened for a long time.\n\nWe did not come down here to hide. We followed the water. It was singing, and nobody up there had asked it to.\n\nWhoever comes in peace may drink. Whoever raises a hand against one of us raises it against the well.")
            }
            Type::FARM => { Str::NULL }
            _ => { s!("") }
        });
    }
    pub fn level(t: Type) -> f64 {
        if !t.lord.get().is_null() { 3. } else if t == Type::FALLEN { 3.4 } else if t == Type::SHRINE { 2.4 } else if t == Type::CASTLE { 2. } else { 1.2 }
    }
    /// Takes away what the hill would push into rooms and yards.
    pub fn clearing(&self) {
        let low: Map<i64, i32> = Map::new();
        let t: Ref<Blueprint> = self.b.rotated(self.site.turns.get());
        for c in t.cells.look() {
            if c[3] & 255 != Blocks::AIR && !Props::hangs(c[3] & 255) { low.merge(Settle::key(c[0], c[2]), c[1], |&a0: &i32, &a1: &i32| min(a0, a1)); }
        }
        let c: Ref<gen_::Col> = gen_::Col::new();
        for e in low.entries().iter() {
            if e.get_value() < 0 {
                let x: i32 = (e.get_key() >> 32) as i32;
                let z: i32 = e.get_key() as i32;
                let h: f64 = self.g.column((self.site.x.get() + x) as f64 + 0.5, (self.site.z.get() + z) as f64 + 0.5, &c).h.get() + 3.;
                {
                    let mut y: i32 = self.top.get();
                    while (y as f64) < h {
                        self.f.peek().add(self.site.x.get() + x, y, self.site.z.get() + z, Blocks::AIR, 0);
                        y += 1;
                    }
                }
            }
        }
    }
    pub fn spin_4(&self, mut x: i32, y: i32, mut z: i32, mut s: i32) -> Arr<i32> {
        {
            let mut t: i32 = 0;
            while t < self.site.turns.get() {
                let n: i32 = -z;
                z = x;
                x = n;
                s = arr![2, 3, 1, 0][s];
                t += 1;
            }
        }
        arr![self.site.x.get() + x, self.top.get() + y, self.site.z.get() + z, s]
    }
    pub fn spin(&self, p: &Arr<f64>) -> Arr<f64> {
        if p.is_null() { return Arr::NULL; }
        let mut x: f64 = p[0];
        let mut z: f64 = p[2];
        let mut a: f64 = p[3];
        {
            let mut t: i32 = 0;
            while t < self.site.turns.get() {
                let n: f64 = -z;
                z = x;
                x = n;
                a -= PI / 2.;
                t += 1;
            }
        }
        arr![self.site.x.get() as f64 + 0.5 + x, self.top.get() as f64 + p[1], self.site.z.get() as f64 + 0.5 + z, a]
    }
    /// For tests: who lives here, as in Chunk.npcs.
    pub fn people(&self) -> List<Arr<i32>> { self.f.peek().npcs.clone() }
    pub fn finish(&self) {
        for q in self.folk.iter() {
            let a: Arr<i32> = self.spin_4(q[0], q[1], q[2], 0);
            let w: Arr<i32> = if q[4] == -99 { Arr::NULL } else { self.spin_4(q[3], q[4], q[5], q[6]) };
            self.f.peek().npcs.add(arr![a[0], a[1], a[2], if w.is_null() { a[0] } else { w[0] }, if w.is_null() { -1 } else { w[1] },
                if w.is_null() { a[2] } else { w[2] }, if w.is_null() { 0 } else { w[3] }, q[7], self.rnd.next_int_below(1_i32 << 20)]);
        }
        if !self.chest0.peek().is_null() {
            self.chest.set(self.spin_4(self.chest0.peek()[0], self.chest0.peek()[1], self.chest0.peek()[2], 0));
        }
        if !self.book0.peek().is_null() { self.book.set(self.spin_4(self.book0.peek()[0], self.book0.peek()[1], self.book0.peek()[2], 0)); }
        if !self.scope0.peek().is_null() {
            self.scope.set(self.spin_4(self.scope0.peek()[0], self.scope0.peek()[1], self.scope0.peek()[2], 0));
        }
        if !self.gate0.peek().is_null() { self.gate.set(self.spin_4(self.gate0.peek()[0], self.gate0.peek()[1], self.gate0.peek()[2], 0)); }
        self.fall.set(self.spin(self.fall0.peek()));
        for q in self.spots0.iter() { self.spots.add(self.spin(&q)); }
        self.seat.set(self.spin(self.seat0.peek()));
        for q in self.foes0.iter() { self.foes.add(self.spin(&q)); }
    }
    /// Is this point inside the cavern of the lizard folk?
    pub fn deep(&self, x: f64, y: f64, z: f64) -> bool {
        self.site.type_.get() == Type::DEEPWELL && max((x - self.site.x.get() as f64).abs(), (z - self.site.z.get() as f64).abs()) < 35.
            && y > (self.top.get() - 5) as f64 && y < (self.top.get() + 31) as f64
    }
    /// Somebody lives here: bed, place of work and the side they look to.
    pub fn lives(&self, j: Job, bx: i32, by: i32, bz: i32, wx: i32, wy: i32, wz: i32, side: i32) { self.folk.add(arr![bx, by, bz, wx, wy, wz, side,
        j.ordinal()]); }
    pub fn foe(&self, x: f64, y: f64, z: f64, yaw: f64) { self.foes0.add(arr![x, y, z, yaw]); }
    pub fn prop(&self, x: i32, y: i32, z: i32, id: i32, side: i32) { self.b.set(x, y, z, Props::at(id, side)); }
    pub fn prop_6(&self, x: i32, y: i32, z: i32, id: i32, side: i32, dye: i32) { self.b.set(x, y, z, Props::at_3(id, side, dye)); }
    /// Masonry with a stone of another colour here and there.
    pub fn wall(&self, x: i32, y: i32, z: i32) -> i32 {
        let q: f64 = self.g.N.hash(self.site.x.get() + x * 7 + y * 131, self.site.z.get() + z * 13 + y * 17, 772);
        if q < 0.07 { if self.base.get() == Blocks::BR_SLATE { Blocks::COBBLE } else { self.base.get() } } else if q < 0.10
            && self.stone.get() == Blocks::BR_STONE { Blocks::BR_MOSSY } else { self.stone.get() }
    }
    /// Puts another drawing in.
    pub fn put(&self, o: &Ref<Blueprint>, x: i32, y: i32, z: i32, turns: i32) {
        for c in o.rotated(turns).cells.iter() { self.b.set(x + c[0], y + c[1], z + c[2], c[3]); }
    }
    /// Puts a house of the region in, with everybody who lives there.
    pub fn house(&self, job: Job, x: i32, z: i32, turns: i32) -> Ref<houses::Plan> {
        let p: Ref<houses::Plan> = Houses::new(&Houses::style(self.site.bio.get(), false), &self.rnd, self.site.state.peek().a.get(),
            self.site.state.peek().b.get()).build(job).turned(turns);
        self.put(p.b.peek(), x, 0, z, 0);
        {
            let mut i: i32 = 0;
            while i < p.beds.size() {
                let q: Arr<i32> = p.beds.get(i);
                let w: Arr<i32> = if i == 0 { p.work.get() } else { Arr::NULL };
                if w.is_null() { self.lives(p.folk.get(i), x + q[0], q[1], z + q[2], 0, -99, 0, 0); } else { self.lives(p.folk.get(i), x + q[0], q[1], z
                    + q[2], x + w[0], w[1], z + w[2], w[3]); }
                i += 1;
            }
        }
        p
    }
    pub fn tree(&self, x: i32, z: i32, log: i32, leaf: i32, h: i32) {
        for y in 0..h { self.b.set(x, y, z, log | Blocks::PLACED); }
        for y in h - 2..=h + 2 {
            for c in -3..=3 {
                for a in -3..=3 {
                    if ((a * a + c * c) as f64 + ((y - h) * (y - h)) as f64 * 1.8).sqrt() < 2.9 + 0.5 * self.g.N.n3((x + a) as f64 * 0.5, y as f64 * 0.5, (z
                        + c) as f64 * 0.5) && self.b.get(x + a, y, z + c) == 0 { self.b.set(x + a, y, z + c, leaf); }
                }
            }
        }
    }
    /// A round tower: a foot that runs out, a crown on corbels, and a pointed roof or battlements.
    pub fn round(&self, cx: i32, cz: i32, q: f64, y0: i32, h: i32, pointed: bool, step: i32) {
        let n: i32 = (q + 2.).ceil() as i32;
        for z in -n..=n {
            for x in -n..=n {
                let d: f64 = hypot(x as f64, z as f64);
                let X: i32 = cx + x;
                let Z: i32 = cz + z;
                if d < q + 0.35 {
                    let in_: bool = d < q - 0.8;
                    for y in y0 - 1..=h {
                        self.b.set(X, y, Z, if y == y0 - 1 {
                            if in_ { if self.beam.get() == Blocks::LOG_OAK { Blocks::P_OAK } else { Blocks::COBBLE } } else { self.base.get() }
                        } else if in_ { if step > 0 && y > y0 && (y - y0) % step == 0
                            && y < h { Blocks::P_OAK } else { Blocks::AIR } } else if y == h { self.trim.get() } else { self.wall(X, y, Z) });
                    }
                } else if y0 == 0 && d < q + 1.15 {
                    self.b.set(X, -1, Z, self.base.get());
                    let s: i32 = if x.abs() > z.abs() { if x > 0 { 1 } else { 0 } } else if z > 0 { 3 } else { 2 };
                    if self.b.get(X, 0, Z) == 0 || self.b.get(X, 0, Z) == Blocks::AIR { self.b.set(X, 0, Z, Blueprint::sh(self.base.get(), Blocks::S_SLOPE
                        + s)); }
                }
                if d < q + 1.3 {
                    let edge: bool = d >= q + 0.3;
                    if edge {
                        self.b.set(X, h, Z, Blueprint::sh(self.trim.get(), Blocks::S_SLAB_TOP));
                        self.b.set(X, h + 1, Z, self.stone.get());
                        if !pointed {
                            self.b.set(X, h + 2, Z, if floor_mod(round((z as f64).atan2(x as f64) * (q + 1.) / 1.7) as i32,
                                2) == 0 { self.stone.get() } else { Blueprint::sh(self.trim.get(), Blocks::S_SLAB) });
                        }
                    } else if h > 0 {
                        self.b.set(X, h, Z, if d < q - 0.8 { Blocks::P_OAK } else { self.trim.get() });
                        for y in 1..=2 { self.b.set(X, h + y, Z, Blocks::AIR); }
                    }
                }
            }
        }
        if pointed {
            for z in -n..=n {
                for x in -n..=n {
                    let d: f64 = hypot(x as f64, z as f64);
                    if d < q + 1.3 && d >= q + 0.3 {
                        for y in 2..=3 {
                            self.b.set(cx + x, h + y, cz + z, if y == 2 && (x == 0 || z == 0) { Blueprint::sh(Blocks::GLASS,
                                if x == 0 { Blocks::S_PANEL_X } else { Blocks::S_PANEL_Z }) } else { self.stone.get() });
                        }
                    } else if d < q + 0.3 { self.b.set(cx + x, h + 3, cz + z, Blocks::AIR); }
                }
            }
            Houses::cone_8(&self.b, cx, cz, q + 1., h + 4, if q > 3. { 0.8 } else { 0.72 }, self.roof.get(), Props::at_3(Props::PENNANT, 3, self.dye_a.get()));
        }
        for y in (y0 + 2..h - 1).step_by(4) {
            for s in 0..4 {
                let d: i32 = round(q - 0.1) as i32;
                let x: i32 = if s == 0 { -d } else if s == 1 { d } else { 0 };
                let z: i32 = if s == 2 { -d } else if s == 3 { d } else { 0 };
                if q > 3. {
                    self.b.set(cx + x, y, cz + z, Blueprint::sh(Blocks::GLASS, if s < 2 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }));
                }
            }
        }
    }
    pub fn ladder(&self, x: i32, z: i32, y0: i32, y1: i32, side: i32) {
        for y in y0..=y1 { self.b.set(x, y, z, Blocks::LADDER | side << 8); }
    }
    pub fn castle(&self) {
        let fallen: bool = self.site.type_.get() == Type::FALLEN;
        let yard: i32 = if self.site.bio.get() == 4 || self.site.bio.get() == Gen::BADLANDS { Blocks::SAND | Blocks::PLACED } else if self.site.bio.get() == 7 { Blocks::SNOW | Blocks::PLACED } else { Blocks::GRASS | Blocks::PLACED };
        for z in -Place::A..=Place::A {
            for x in -Place::A..=Place::A {
                let way: f64 = min((x.abs() - 2) as f64, 6. - hypot(x as f64, (z - 3) as f64));
                let q: f64 = self.g.N.n2((self.site.x.get() + x) as f64 * 0.2, (self.site.z.get() + z) as f64 * 0.2);
                self.b.set(x, -1, z, if z > -4 && (x.abs() as f64) < 2.6 + q || hypot(x as f64, (z - 3) as f64) < 6. + q || z < 1 && z > -5 && x.abs() < 11 {
                    if q > 0.1 { Blocks::COBBLE } else if self.base.get() == Blocks::BR_CLAY { Blocks::BR_CLAY } else { Blocks::BR_STONE }
                } else { yard });
            }
        }
        // curtain wall: a sloping foot, a walk along the top, battlements that lean out on corbels
        for s in 0_i32..4 {
            for k in -Place::A - 1..=Place::A + 1 {
                for w in -1_i32..=3 {
                    let d: i32 = Place::A - 1 + w;
                    let x: i32 = if s == 0 { -d } else if s == 1 { d } else { k };
                    let z: i32 = if s == 2 { -d } else if s == 3 { d } else { k };
                    let in_: i32 = s ^ 1;
                    if w == 3 {
                        self.b.set(x, -1, z, self.base.get());
                        self.b.set(x, 0, z, Blueprint::sh(self.base.get(), Blocks::S_SLOPE + in_));
                        if floor_mod(k, 2) == 0 { self.prop(x, 6, z, Props::CORBEL, s); }
                        self.b.set(x, 7, z, self.stone.get());
                        if floor_mod(k, 3) != 0 { self.b.set(x, 8, z, self.stone.get()); } else { self.b.set(x, 8, z, Blueprint::sh(self.trim.get(),
                            Blocks::S_SLAB)); }
                        continue;
                    }
                    for y in -1..=6 {
                        self.b.set(x, y, z, if y < 1 { self.base.get() } else if y == 6 { self.trim.get() } else { self.wall(x, y, z) });
                    }
                    self.b.set(x, 7, z, Blocks::AIR);
                    self.b.set(x, 8, z, Blocks::AIR);
                    if w == -1 && floor_mod(k, 2) == 0 && k.abs() < Place::A - 5 { self.b.set(x, 7, z, Blueprint::sh(self.beam.get(), Blocks::S_FENCE)); }
                    if w == 2 && floor_mod(k, 6) == 0 && k.abs() > 7 {
                        for y in 0..6 {
                            self.b.set(if s == 0 { x - 1 } else if s == 1 { x + 1 } else { x }, y, if s == 2 { z - 1 } else if s == 3 { z + 1 } else { z },
                                if y == 5 { Blueprint::sh(self.stone.get(), Blocks::S_SLOPE + in_) } else { self.stone.get() });
                        }
                    }
                }
            }
        }
        for i in 0..4 {
            let x: i32 = if i % 2 == 0 { -Place::A } else { Place::A };
            let z: i32 = if i < 2 { -Place::A } else { Place::A };
            self.round(x, z, 4.2, 0, 11 + (if i == self.site.seed.get() % 3 { 3 } else { 0 }), i + self.site.seed.get() & 1 == 0 || i < 2, 7);
            let ix: i32 = if x > 0 { -1 } else { 1 };
            let iz: i32 = if z > 0 { -1 } else { 1 };
            self.b.set(x + ix * 4, 0, z, Blocks::AIR).set(x + ix * 4, 1, z, Blocks::AIR);
            for y in 7..=8 {
                self.b.set(x + ix * 4, y, z, Blocks::AIR).set(x, y, z + iz * 4, Blocks::AIR);
                self.b.set(x + ix * 4, y, z + iz, Blocks::AIR);
                self.b.set(x + ix, y, z + iz * 4, Blocks::AIR);
            }
            self.ladder(x, z - 3, 0, 10, 2);
            self.b.set(x + 2, 0, z + 1, Blocks::BED).set(x - 2, 0, z + 1, Blocks::BED).set(x + 1, 0, z + 2, Props::at(Props::RACK, 2)).set(x - 1, 0, z + 2,
                Props::at(Props::BARREL, 2)).set(x + 2, 2, z - 1, Props::at(Props::WALL_LAMP, 0));
            if !fallen {
                self.lives(Job::GUARD, x + 1, 0, z + 1, if i < 2 { if i == 0 { -3 } else { 3 } } else if i == 2 { -4 } else { 4 }, 0,
                    if i < 2 { -2 } else { Place::A + 4 }, 3);
                self.lives(Job::GUARD, x - 1, 0, z + 1, if i % 2 == 0 { -Place::A + 1 } else { Place::A - 1 }, 7, if i < 2 { -7 } else { 7 }, i % 2);
            }
        }
        self.gatehouse(fallen);
        self.keep(fallen);
        // the yard: smithy, stable, exercise ground, a well and a few trees
        for z in 1..=8 {
            for x in 12..=16 {
                self.b.set(x, -1, z, Blocks::COBBLE);
                self.b.set(x, 3 + (if x > 13 { 1 } else { 0 }), z, Blueprint::sh(self.roof.get(), if x == 13 || x == 15 { Blocks::S_SLAB_TOP } else if x == 12
                    || x == 14 { Blocks::S_SLAB } else { Blocks::S_SLAB_TOP }));
            }
        }
        for z in (1..=8).step_by(7) {
            for y in 0..3 { self.b.set(12, y, z, Blueprint::sh(self.beam.get(), Blocks::S_PILLAR)); }
        }
        self.b.set(15, 0, 3, Blocks::FURNACE).set(16, 0, 3, Blocks::BR_STONE).set(16, 1, 3, Blocks::BR_STONE);
        self.prop(14, 0, 5, Props::ANVIL, 0);
        self.prop(16, 0, 6, Props::RACK, 0);
        self.prop(16, 0, 7, Props::RACK, 0);
        self.prop(13, 0, 2, Props::TROUGH, 0);
        self.prop(15, 0, 8, Props::GRINDSTONE, 2);
        self.b.set(16, 0, 1, Blocks::BED);
        self.prop(16, 2, 5, Props::WALL_LAMP, 0);
        if !fallen { self.lives(Job::SMITH, 15, 0, 1, 15, 0, 5, 0); }
        for z in 1..=9 {
            for x in -16..=-12 {
                self.b.set(x, 3 + (if x < -13 { 1 } else { 0 }), z, Blueprint::sh(self.roof.get(), if x == -13
                    || x == -15 { Blocks::S_SLAB_TOP } else if x == -12 || x == -14 { Blocks::S_SLAB } else { Blocks::S_SLAB_TOP }));
            }
        }
        for z in (1..=9).step_by(4) {
            for y in 0..3 { self.b.set(-12, y, z, Blueprint::sh(self.beam.get(), Blocks::S_PILLAR)); }
        }
        for z in (1..=9).step_by(4) {
            for x in -16..-12 { self.b.set(x, 0, z, Blueprint::sh(self.beam.get(), Blocks::S_FENCE)); }
        }
        self.prop(-16, 0, 3, Props::HAY, 1);
        self.prop(-16, 0, 7, Props::HAY, 1);
        self.prop(-15, 0, 3, Props::TROUGH, 1);
        self.prop(-15, 0, 7, Props::TROUGH, 1);
        self.prop(-13, 0, 10, Props::HAY, 1);
        self.prop(-14, 0, 10, Props::SACKS, 1);
        self.prop(9, 0, 12, Props::DUMMY, 0);
        self.prop(9, 0, 14, Props::DUMMY, 0);
        self.prop(12, 0, 13, Props::RACK, 0);
        self.prop(-9, 0, 13, Props::LOGPILE, 1);
        self.prop(-10, 0, 14, Props::CRATE, 1);
        self.prop(-9, 0, 14, Props::CRATE, 1);
        self.prop(-9, 1, 14, Props::CRATE, 2);
        self.put(&Blueprint::well(), -6, 0, 9, 0);
        for i in 0..4 {
            let x: i32 = if i % 2 == 0 { -5 } else { 5 };
            let z: i32 = if i < 2 { 0 } else { 7 };
            if i == 2 { continue; }
            self.prop(x, 0, z, Props::LAMPPOST, 3);
        }
        if yard != Blocks::SAND | Blocks::PLACED {
            self.tree(-10, -6, if self.site.bio.get() == 3 { Blocks::LOG_CHERRY } else { Blocks::LOG_OAK },
                if self.site.bio.get() == 3 { Blocks::L_CHERRY } else if self.site.bio.get() == 2 { Blocks::L_AUTUMN } else { Blocks::L_OAK }, 5);
            self.tree(12, -8, Blocks::LOG_OAK, if self.site.bio.get() == 3 { Blocks::L_CHERRY } else if self.site.bio.get() == 2 { Blocks::L_AUTUMN } else { Blocks::L_OAK }, 6);
            for i in 0..120 {
                let x: i32 = self.r.set_next(33) - 16;
                let z: i32 = self.r.set_next(33) - 16;
                if self.b.get(x, -1, z) == yard && self.b.get(x, 0, z) == 0 {
                    self.b.set(x, 0, z, if self.r.next() < 0.3 { Blocks::FL_WHITE } else if self.r.next() < 0.4 { Blocks::FL_RED } else { Blocks::TALLGRASS });
                }
            }
        }
        if fallen {
            for q in arr![arr![-3., 0., 10., 0.], arr![4., 0., 9., 0.], arr![-8., 0., 3., 1.], arr![9., 0., 2., -1.], arr![0., 0., 0., 0.], arr![-3., 0., -8.,
                0.], arr![3., 0., -9., 0.], arr![0., 7., -10., 0.]].iter() { self.foe(q[0], q[1], q[2], q[3]); }
            self.foe(0., 0., -12., 0.);
        }
        let who: i32 = self.r.set_next(Mob::st().NAMES.len());
        let other: i32 = self.r.set_next(Mob::st().NAMES.len());
        let years: i32 = 40 + self.r.set_next(200);
        self.words(&(if fallen { arr![who, other, years, 3 + self.r.set_next(6)] } else { arr![who, other, years] }));
    }
    pub fn gatehouse(&self, fallen: bool) {
        for s in (-1..=1).step_by(2) {
            for x in 2..=6 {
                for z in Place::A - 3..=Place::A + 3 {
                    let edge: bool = x == 2 || x == 6 || z == Place::A - 3 || z == Place::A + 3;
                    for y in -1..=11 {
                        self.b.set(s * x, y, z, if y < 1 { self.base.get() } else if y == 11 { self.trim.get() } else if edge { self.wall(s * x, y,
                            z) } else if y == 6 { Blocks::P_OAK } else { Blocks::AIR });
                    }
                    let out: bool = x == 6 || z == Place::A - 3 || z == Place::A + 3 || x == 2;
                    self.b.set(s * x, 12, z, if out { if x + z & 1 == 0 { self.stone.get() } else { Blueprint::sh(self.trim.get(),
                        Blocks::S_SLAB) } } else { Blocks::AIR });
                }
            }
        }
        for x in -7_i32..=7 {
            for z in arr![Place::A - 4, Place::A + 4].iter() {
                let z: i32 = z;
                if x.abs() > 1 {
                    self.b.set(x, 11, z, Blueprint::sh(self.trim.get(), Blocks::S_SLAB_TOP));
                    self.b.set(x, 12, z, if x & 1 == 0 { self.stone.get() } else { Blueprint::sh(self.trim.get(), Blocks::S_SLAB) });
                    if x & 1 == 0 { self.prop(x, 10, z, Props::CORBEL, if z > Place::A { 3 } else { 2 }); }
                    if z > Place::A {
                        self.b.set(x, -1, z, self.base.get());
                        self.b.set(x, 0, z, Blueprint::sh(self.base.get(), Blocks::S_SLOPE + 3 - 1));
                    }
                }
            }
        }
        // the way through: an arch, a raised gate, a room above
        for z in Place::A - 3..=Place::A + 3 {
            for x in -1_i32..=1 {
                self.b.set(x, -1, z, Blocks::COBBLE);
                for y in 0_i32..=11 {
                    self.b.set(x, y, z, if y < 4 { Blocks::AIR } else if y == 4 {
                        if x == 0 { Blocks::AIR } else { Blueprint::sh(self.stone.get(), Blocks::S_STAIR_TOP + (if x < 0 { 1 } else { 0 })) }
                    } else if y == 5 { self.trim.get() } else if y < 10 {
                        if (z - Place::A).abs() == 3 { if y == 7 && x == 0 { Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X) } else { self.wall(x, y,
                            z) } } else { Blocks::AIR }
                    } else if y == 10 { self.trim.get() } else { Blocks::AIR });
                }
                if (z - Place::A).abs() == 3 {
                    self.b.set(x, 11, z, if x == 0 { self.stone.get() } else { Blueprint::sh(self.trim.get(), Blocks::S_SLAB) });
                }
            }
        }
        for x in -1..=1 { self.prop(x, 4, Place::A + 1, Props::BARS, 3); }
        for s in (-1..=1).step_by(2) {
            self.prop_6(s * 4, 4, Place::A + 4, Props::BANNER, 3, if s < 0 { self.dye_a.get() } else { self.dye_b.get() });
            self.prop(s * 2, 2, Place::A + 4, Props::WALL_LAMP, 3);
            self.prop_6(s * 4, 13, Place::A, Props::PENNANT, 3, self.dye_a.get());
            self.b.set(s * 4, 12, Place::A, self.trim.get());
            self.prop(s * 3, 0, Place::A + 6, Props::BRAZIER, 3);
            self.b.set(s * 4, 8, Place::A + 3, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
            for y in 7..=8 {
                for z in Place::A - 1..=Place::A + 1 { self.b.set(s * 6, y, z, Blocks::AIR); }
            }
            for y in 0..2 { self.b.set(s * 4, y, Place::A - 3, Blocks::AIR); }
            self.ladder(s * 5, Place::A - 2, 0, 11, 2);
        }
        // the road to the gate: wide at the bridge, then it winds away and thins out into the land
        for z in Place::A + 5..=Place::A + 13 {
            for x in -5_i32..=5 {
                let k: f64 = (z - Place::A - 5) as f64 / 8.;
                let mid: f64 = hpcore::exact::sin(k * 2.6 + (self.site.seed.get() % 7) as f64) * 2.2 * k;
                let wide: f64 = 2.9 - 1.3 * k;
                let edge: f64 = wide - (x as f64 - mid).abs();
                if edge > 0.8 || edge > 0. && self.g.N.hash(x + self.site.x.get(), z + self.site.z.get(), 773) < 0.75 - 0.35 * k {
                    self.f.peek().paint(self.spin_4(x, 0, z, 0)[0], self.floor(x, z), self.spin_4(x, 0, z, 0)[2], Blocks::PATH, 0, 0);
                }
            }
        }
    }
    pub fn floor(&self, x: i32, z: i32) -> i32 {
        let q: Arr<i32> = self.spin_4(x, 0, z, 0);
        self.g.ground_y(q[0] as f64 + 0.5, q[2] as f64 + 0.5)
    }
    pub fn keep(&self, fallen: bool) {
        let x0: i32 = -9;
        let x1: i32 = 9;
        let z0: i32 = -15;
        let z1: i32 = -4;
        for y in -1_i32..=11 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let ex: bool = x == x0 || x == x1;
                    let ez: bool = z == z0 || z == z1;
                    let e: bool = ex || ez;
                    let v: i32 = if y == -1 {
                        if e { self.base.get() } else if x + z & 1 == 0 && x.abs() < 4 { Blocks::MARBLE } else { Blocks::P_OAK }
                    } else if y == 6 { if e { self.trim.get() } else { Blocks::P_OAK } } else if y == 11 { if e { self.trim.get() } else { Blocks::COBBLE } } else if e { self.wall(x, y, z) } else { Blocks::AIR };
                    self.b.set(x, y, z, v);
                }
            }
        }
        // pillars that stand out from the wall, tall windows between them
        for s in 0_i32..4 {
            let n: i32 = if s < 2 { z1 - z0 } else { x1 - x0 };
            for k in 0_i32..=n {
                let x: i32 = if s == 0 { x0 } else if s == 1 { x1 } else { x0 + k };
                let z: i32 = if s == 2 { z0 } else if s == 3 { z1 } else { z0 + k };
                let ox: i32 = x + (if s == 0 { -1 } else if s == 1 { 1 } else { 0 });
                let oz: i32 = z + (if s == 2 { -1 } else if s == 3 { 1 } else { 0 });
                let u: i32 = floor_mod(k - n / 2, 4);
                let door: bool = s == 3 && x.abs() < 3;
                if u == 2 && !door {
                    for y in -1..=9 {
                        self.b.set(ox, y, oz, if y < 1 { self.base.get() } else if y == 9 { Blueprint::sh(self.trim.get(), Blocks::S_SLOPE
                            + (s ^ 1)) } else { self.stone.get() });
                    }
                } else {
                    self.b.set(ox, -1, oz, self.base.get());
                    if !door { self.b.set(ox, 0, oz, Blueprint::sh(self.base.get(), Blocks::S_SLOPE + (s ^ 1))); }
                    if u == 0 && k > 1 && k < n - 1 && !door {
                        for y in 2..=4 {
                            self.b.set(x, y, z, Blueprint::sh(Blocks::GLASS, if s < 2 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }));
                        }
                        for y in 8..=9 {
                            self.b.set(x, y, z, Blueprint::sh(Blocks::GLASS, if s < 2 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }));
                        }
                        self.b.set(ox, 1, oz, Blueprint::sh(self.trim.get(), Blocks::S_SLAB_TOP));
                        self.b.set(ox, 5, oz, Blueprint::sh(self.trim.get(), Blocks::S_SLAB));
                    }
                }
                self.b.set(ox, 11, oz, self.stone.get());
                self.b.set(ox, 12, oz, if k & 1 == 0 { self.stone.get() } else { Blueprint::sh(self.trim.get(), Blocks::S_SLAB) });
                if u % 2 == 0 { self.prop(ox, 10, oz, Props::CORBEL, s); }
            }
        }
        for s in (-1..=1).step_by(2) {
            self.round(s * 9, z1, 2.1, 7, 15, true, 0);
            self.round(s * 9, z0, 2.1, 7, 15, true, 0);
        }
        // the great tower rises out of the middle
        for y in 11_i32..=23 {
            for z in -14_i32..=-8 {
                for x in -3_i32..=3 {
                    let e: bool = x.abs() == 3 || z == -14 || z == -8;
                    let cor: bool = x.abs() == 3 && (z == -14 || z == -8);
                    self.b.set(x, y, z, if y == 11 || y == 17 { if e { self.trim.get() } else { Blocks::P_OAK } } else if e { if cor { self.trim.get() } else { self.wall(x, y, z) } } else { Blocks::AIR });
                }
            }
        }
        for y in arr![14, 15, 20, 21].iter() {
            for s in (-1..=1).step_by(2) {
                self.b.set(s * 3, y, -11, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
                self.b.set(0, y, if s < 0 { -14 } else { -8 }, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
            }
        }
        for z in -15_i32..=-7 {
            for x in -4_i32..=4 {
                if x.abs() == 4 || z == -15 || z == -7 {
                    self.b.set(x, 24, z, self.stone.get());
                    if x + z & 1 == 0 {
                        self.prop(x, 23, z, Props::CORBEL, if x.abs() == 4 { if x > 0 { 1 } else { 0 } } else if z == -7 { 3 } else { 2 });
                    }
                } else { self.b.set(x, 24, z, Blocks::P_OAK); }
            }
        }
        Houses::cover_10(&self.b, houses::Roof::HIP, -4, 4, -15, -7, 25, self.roof.get(), self.trim.get(), self.stone.get());
        self.prop_6(0, 30, -11, Props::PENNANT, 3, self.dye_a.get());
        self.b.set(0, 12, -8, Blocks::AIR).set(0, 13, -8, Blocks::AIR);
        // the door, with banners and steps
        for x in -1..=1 {
            for y in 0..4 {
                self.b.set(x, y, z1, if y == 3 && x != 0 { Blueprint::sh(self.stone.get(), Blocks::S_STAIR_TOP
                    + (if x < 0 { 1 } else { 0 })) } else { Blocks::AIR });
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in -1..=4 {
                self.b.set(s * 2, y, z1 + 1, if y < 0 { self.base.get() } else if y == 4 { Blueprint::sh(self.trim.get(),
                    Blocks::S_SLAB) } else { Blueprint::sh(self.trim.get(), Blocks::S_PILLAR) });
            }
            self.prop_6(s * 4, 3, z1 + 1, Props::BANNER, 3, if s < 0 { self.dye_a.get() } else { self.dye_b.get() });
            self.prop(s * 3, 0, z1 + 2, Props::BRAZIER, 3);
        }
        self.b.fill(-1, 4, z1 + 1, 1, 4, z1 + 1, Blueprint::sh(self.trim.get(), Blocks::S_SLAB));
        // the great hall
        for s in (-1..=1).step_by(2) {
            for z in (-13..=-6).step_by(7) {
                for y in 0..=5 {
                    self.b.set(s * 4, y, z, if y == 0 || y == 5 { self.trim.get() } else { Blueprint::sh(self.stone.get(), Blocks::S_PILLAR) });
                }
            }
            for z in -11..=-8 { self.prop(s * 5, 0, z, Props::TABLE, if s > 0 { 0 } else { 1 }); }
            self.prop(s * 5, 1, -10, Props::CANDLES, 3);
            self.prop_6(s * 5, 1, -8, Props::VASES, 3, self.dye_b.get());
            for z in -11..=-8 { self.prop_6(s * 6, 0, z, Props::CHAIR, if s > 0 { 0 } else { 1 }, self.dye_a.get()); }
            self.prop_6(s * 8, 3, -9, Props::BANNER, if s > 0 { 0 } else { 1 }, self.dye_a.get());
            self.prop(s * 8, 0, -14, Props::BRAZIER, 3);
            self.prop(s * 2, 0, -14, Props::STATUE, 3);
            self.prop_6(s * 3, 3, -14, Props::BANNER, 3, self.dye_b.get());
            self.prop(s * 8, 3, -6, Props::WALL_LAMP, if s > 0 { 0 } else { 1 });
        }
        for z in -13..=-6 { self.prop_6(0, 0, z, Props::RUG, 3, self.dye_a.get()); }
        self.b.set(0, 0, -14, self.trim.get());
        self.prop_6(0, 1, -14, Props::THRONE, 3, self.dye_a.get());
        for x in -1..=1 { self.b.set(x, 0, -13, Blueprint::sh(Blocks::MARBLE, Blocks::S_SLAB)); }
        self.seat0.set(arr![0., 1., -13., 0.]);
        self.b.set(3, 5, -10, Blueprint::sh(self.beam.get(), Blocks::S_FENCE));
        self.b.set(3, 4, -10, Blocks::LANTERN).set(-3, 5, -10, Blueprint::sh(self.beam.get(), Blocks::S_FENCE)).set(-3, 4, -10, Blocks::LANTERN);
        self.ladder(8, -11, 0, 5, 1);
        self.b.set(8, 6, -11, Blocks::LADDER | 1_i32 << 8);
        self.b.set(8, 5, -11, Blocks::LADDER | 1_i32 << 8);
        // above: books, beds and what the castle keeps under lock
        for z in -14..=-11 {
            self.b.set(-8, 7, z, Blocks::SHELF).set(-8, 8, z, if z == -12 { Blocks::LANTERN } else { Blocks::SHELF });
        }
        self.prop_6(-6, 7, -12, Props::LECTERN, 1, self.dye_a.get());
        self.book0.set(arr![-6, 7, -12]);
        self.prop(-4, 7, -14, Props::MAPTABLE, 3);
        self.prop(-8, 7, -7, Props::HARP, 1);
        self.prop(-7, 7, -5, Props::SHRUB, 2);
        self.b.set(0, 7, -14, Blocks::CHEST);
        self.chest0.set(arr![0, 7, -14]);
        self.b.set(1, 7, -14, Blocks::CHEST);
        self.prop_6(-1, 7, -14, Props::GOODS, 3, self.dye_b.get());
        self.prop_6(2, 7, -14, Props::VASES, 3, self.dye_a.get());
        self.prop_6(0, 7, -10, Props::RUG, 3, self.dye_b.get());
        self.b.set(5, 7, -14, Blocks::BED).set(6, 7, -14, Props::at(Props::CANDLES, 3)).set(4, 7, -14, Blocks::SHELF).set(7, 7, -5, Blocks::BED).set(5, 7, -5,
            Blocks::BED).set(6, 7, -5, Props::at(Props::CRATE, 2));
        self.ladder(-8, -9, 7, 11, 1);
        self.ladder(2, -13, 12, 22, 2);
        if !fallen {
            self.lives(Job::ELDER, 5, 7, -13, 0, 1, -13, 3);
            self.lives(Job::SCRIBE, 7, 7, -6, -5, 7, -12, 0);
            self.lives(Job::INNKEEPER, 5, 7, -6, 6, 0, -6, 3);
        }
    }
    /// Time: what stands high comes down, walls get gaps, green things move in.
    pub fn fall(&self) {
        let N: Ref<Noise> = self.g.N.clone();
        let cut: Map<i64, i32> = Map::new();
        let late: List<Arr<i32>> = List::new();
        for c in self.b.cells.look() {
            let x: i32 = c[0];
            let y: i32 = c[1];
            let z: i32 = c[2];
            let v: i32 = c[3];
            let id: i32 = v & 255;
            if y < 0 {
                if id != Blocks::COBBLE && N.n2(x as f64 * 0.16 + 5., z as f64 * 0.16) > 0.2 && id == Blocks::P_OAK { c.set(3,
                    Blocks::GRASS | Blocks::PLACED); }
                continue;
            }
            let t: i32 = cut.compute_if_absent(Settle::key(x, z), |&k: &i64| {
                let k = Some(k);
                let n: f64 = N.n2((self.site.x.get() + x) as f64 * 0.075, (self.site.z.get() + z) as f64 * 0.075);
                let m: f64 = N.n2(x as f64 * 0.4, z as f64 * 0.4);
                return (7.5 + n * 17. + m * 2.4 + (if x.abs() < 5 && z < -6 { 7 } else { 0 }) as f64) as i32;
            });
            if id == Blocks::AIR { continue; }
            if y > t || y > 0 && N.hash(x + y * 57, z + y * 91, 774) < 0.05 {
                c.set(3, Blocks::AIR);
                continue;
            }
            if y == t && Blocks::st().KIND[id] as i32 == Blocks::K_CUBE as i32 { c.set(3, if N.hash(x, z, 775) < 0.5 { Blueprint::sh(id,
                Blocks::S_SLAB) } else { v }); } else if id == self.stone.get() && N.hash(x + y * 13, z + y * 7, 776) < 0.4 {
                c.set(3, v & !255 | (if self.stone.get() == Blocks::BR_SAND { Blocks::BR_CLAY } else { Blocks::BR_MOSSY }));
            }
            if id == Blocks::GLASS && N.hash(x, z + y, 777) < 0.7 { c.set(3, Blocks::AIR); }
            if id == Props::WALL_LAMP || id == Blocks::LANTERN || id == Props::LAMPPOST || id == Props::CANDLES {
                if N.hash(x, z, 778) < 0.6 { c.set(3, Blocks::AIR); }
            }
            if id == Blocks::BED || id == Props::DUMMY || id == Props::SHRUB || id == Props::VASES { c.set(3, if id == Blocks::BED { Props::at(Props::WEB,
                1) } else { Blocks::AIR }); }
            if y == 0 && id == Blocks::TALLGRASS { c.set(3, Blocks::FERN); }
        }
        for i in 0..40 {
            let x: i32 = self.r.set_next(35) - 17;
            let z: i32 = self.r.set_next(35) - 17;
            if self.b.get(x, 0, z) == 0 || self.b.get(x, 0, z) == Blocks::AIR {
                self.b.set(x, 0, z, if self.r.next() < 0.3 { Props::at(Props::BONEPILE,
                    self.r.set_next(4)) } else if self.r.next() < 0.4 { Blueprint::sh(self.stone.get(),
                    Blocks::S_SLAB) } else if self.site.bio.get() == 4 { Blocks::DEADBUSH } else { Blocks::FERN });
            }
        }
        for s in 0..4 {
            for k in -Place::A + 5..Place::A - 4 {
                let q: f64 = N.n2(k as f64 * 0.21 + (s * 40) as f64, (self.site.seed.get() % 100) as f64);
                if q < 0. || self.site.bio.get() == 4 || self.site.bio.get() == Gen::BADLANDS { continue; }
                let d: i32 = Place::A - 3;
                let x: i32 = if s == 0 { -d } else if s == 1 { d } else { k };
                let z: i32 = if s == 2 { -d } else if s == 3 { d } else { k };
                {
                    let mut y: i32 = 0;
                    while (y as f64) < 1. + q * 9. {
                        if self.b.get(x, y, z) == 0 && self.b.get(if s == 0 { x - 1 } else if s == 1 { x + 1 } else { x }, y,
                            if s == 2 { z - 1 } else if s == 3 { z + 1 } else { z }) > 79 { self.prop(x, y, z, Props::IVY, s ^ 1); }
                        y += 1;
                    }
                }
            }
        }
    }
    // ------------------------------------------------------------ towers with a view
    pub fn watch(&self) {
        let H1: i32 = 11 + self.r.set_next(4);
        let taken: bool = self.r.next() < 0.42;
        for y in -1_i32..=H1 {
            for z in -3_i32..=3 {
                for x in -3_i32..=3 {
                    let e: bool = x.abs() == 3 || z.abs() == 3;
                    let cor: bool = x.abs() == 3 && z.abs() == 3;
                    self.b.set(x, y, z, if y == -1 { self.base.get() } else if y == 5 { if e { self.trim.get() } else { Blocks::P_OAK } } else if cor { self.trim.get() } else if e { if y < 1 { self.base.get() } else { self.wall(x, y, z) } } else { Blocks::AIR });
                }
            }
        }
        for s in 0_i32..4 {
            for k in -4_i32..=4 {
                let x: i32 = if s == 0 { -4 } else if s == 1 { 4 } else { k };
                let z: i32 = if s == 2 { -4 } else if s == 3 { 4 } else { k };
                self.b.set(x, -1, z, self.base.get());
                if k.abs() == 4 {
                    self.b.set(x, 0, z, Blueprint::sh(self.base.get(), Blocks::S_SLAB));
                    continue;
                }
                self.b.set(x, 0, z, Blueprint::sh(self.base.get(), Blocks::S_SLOPE + (s ^ 1)));
                if k.abs() == 3 {
                    for y in 1..5 {
                        self.b.set(x, y, z, if y == 4 { Blueprint::sh(self.trim.get(), Blocks::S_SLOPE + (s ^ 1)) } else { 0 });
                    }
                }
            }
        }
        self.b.fill(-1, 0, 4, 1, 0, 4, Blocks::AIR);
        Blueprint::door(&self.b, 0, 0, 3, 3);
        self.b.set(0, -1, 5, Blocks::COBBLE);
        for y in (3..H1 - 2).step_by(4) {
            for s in (-1..=1).step_by(2) {
                self.b.set(s * 3, y, 0, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
                self.b.set(0, y, -3, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
                if y > 3 { self.b.set(0, y, 3, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X)); }
            }
        }
        // a wooden room that is wider than the tower, on braces
        let y0: i32 = H1 + 1;
        for z in -5_i32..=5 {
            for x in -5_i32..=5 {
                let e: bool = x.abs() == 5 || z.abs() == 5;
                let cor: bool = x.abs() == 5 && z.abs() == 5;
                self.b.set(x, y0 - 1, z, if e { self.beam.get() } else { Blocks::P_OAK });
                for y in y0..y0 + 3 {
                    self.b.set(x, y, z, if cor { self.beam.get() } else if e {
                        if y == y0 { Blocks::P_OAK } else if y == y0 + 1 && floor_mod(x + z, 2) == 1 { Blueprint::sh(Blocks::GLASS,
                            if x.abs() == 5 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else if y == y0 + 2 { Blocks::P_OAK } else { Blocks::TIMBER }
                    } else { Blocks::AIR });
                }
            }
        }
        for s in 0..4 {
            for k in (-3..=3).step_by(3) {
                self.prop(if s == 0 { -4 } else if s == 1 { 4 } else { k }, y0 - 2, if s == 2 { -4 } else if s == 3 { 4 } else { k }, Props::CORBEL, s);
            }
        }
        Houses::cover_10(&self.b, houses::Roof::HIP, -5, 5, -5, 5, y0 + 3, if self.roof.get() == Blocks::ROOF_TEAL { Blocks::THATCH } else { self.roof.get() },
            self.beam.get(), Blocks::TIMBER);
        self.prop_6(0, y0 + 9, 0, Props::PENNANT, 3, self.dye_a.get());
        self.ladder(0, -2, 0, y0 - 1, 2);
        self.prop(0, y0, 3, Props::TELESCOPE, 3);
        self.scope0.set(arr![0, y0, 3]);
        for x in -1..=1 { self.b.set(x, y0 + 1, 5, Blocks::AIR); }
        self.prop(3, y0, -3, Props::MAPTABLE, 3);
        self.b.set(-4, y0, -4, Blocks::CHEST);
        self.chest0.set(arr![-4, y0, -4]);
        self.prop(-4, y0, 0, Props::TABLE, 1);
        self.b.set(-4, y0 + 1, 0, Blocks::LANTERN);
        self.prop_6(4, y0, 2, Props::CHAIR, 0, self.dye_a.get());
        self.prop_6(0, y0, 0, Props::RUG, 3, self.dye_b.get());
        self.b.set(-2, 0, -2, Blocks::BED);
        self.prop(2, 0, -2, Props::RACK, 3);
        self.prop(2, 0, 0, Props::BARREL, 0);
        self.prop(-2, 0, 1, Props::CRATE, 1);
        self.prop(-2, 1, 1, Props::CANDLES, 1);
        self.prop(4, 0, 6, Props::CAULDRON, 3);
        self.prop(6, 0, 5, Props::LOGPILE, 2);
        self.prop(-4, 0, 6, Props::HAY, 2);
        self.prop_6(-2, 3, 4, Props::BANNER, 3, self.dye_a.get());
        self.prop(2, 2, 4, Props::WALL_LAMP, 3);
        if taken {
            self.foe(3., 0., 8., 0.);
            self.foe(-3., 0., 8., 0.);
            self.foe(6., 0., 7., -1.);
            self.foe(0., y0 as f64, 0., 0.);
        } else {
            self.lives(Job::GUARD, -1, 0, -2, 2, y0, 3, 3);
            self.lives(Job::HUNTER, -1, 0, -1, 3, 0, 5, 3);
        }
    }
    /// A lighthouse gets slimmer in clear steps, so that every ring of it stays round.
    pub fn girth(y: i32) -> f64 { 4.5 - (max(0, y) / 8) as f64 * 0.5 }
    pub fn light(&self) {
        let h: i32 = 21;
        for y in -1..h {
            let q: f64 = Place::girth(y);
            for z in -5..=5 {
                for x in -5..=5 {
                    let d: f64 = hypot(x as f64, z as f64);
                    if d > q + 0.3 {
                        if y < 1 && d < q + 1.2 {
                            self.b.set(x, y, z, if y < 0 { self.base.get() } else { Blueprint::sh(self.base.get(), Blocks::S_SLAB) });
                        }
                        continue;
                    }
                    let in_: bool = d < q - 0.75;
                    self.b.set(x, y, z, if y == -1 { self.base.get() } else if in_ { if y % 7 == 6 { Blocks::P_OAK } else { Blocks::AIR } } else if y < 1 { self.base.get() } else if y > 7 && y % 8 == 0 { self.trim.get() } else if y / 4 % 2 == 0 { Blocks::PLASTER } else if self.site.seed.get() % 2 == 0 { Blocks::BR_CLAY } else { Blocks::BR_SLATE });
                }
            }
        }
        for z in -5_i32..=5 {
            for x in -5_i32..=5 {
                let d: f64 = hypot(x as f64, z as f64);
                if d < 5.3 { self.b.set(x, h, z, if d > 4.4 { self.trim.get() } else { Blocks::P_OAK }); }
                if d >= 4.4 && d < 5.3 {
                    self.prop(x, h + 1, z, Props::RAILING, if x.abs() > z.abs() { if x > 0 { 1 } else { 0 } } else if z > 0 { 3 } else { 2 });
                } else if d >= 2.3 && d < 3.2 {
                    for y in 1_i32..=4 {
                        self.b.set(x, h + y, z, if y == 4 { self.trim.get() } else if x.abs() == z.abs() { self.trim.get() } else { Blocks::GLASS });
                    }
                } else if d < 2.3 { self.b.set(x, h + 4, z, Blocks::P_OAK); }
            }
        }
        self.b.set(0, h + 1, 0, Blocks::LAMP).set(0, h + 2, 0, Blocks::LAMP).set(0, h + 3, 0, Blocks::LAMP);
        self.b.set(3, h + 1, 0, Blocks::AIR).set(3, h + 2, 0, Blocks::AIR);
        Houses::cone_8(&self.b, 0, 0, 3., h + 5, 0.7, Blocks::ROOF_RED, Props::at(Props::VANE, 3));
        self.ladder(0, -3, 0, h, 2);
        for y in 0..h {
            if self.b.get(0, y, -4) == 0 || self.b.get(0, y, -4) == Blocks::AIR { self.b.set(0, y, -4, Blocks::PLASTER); }
        }
        self.b.fill(0, 0, 4, 0, 1, 5, Blocks::AIR);
        Blueprint::door(&self.b, 0, 0, 4, 3);
        for y in (3..h - 2).step_by(6) {
            let d: i32 = (Place::girth(y) + 0.3) as i32;
            self.b.set(d, y, 0, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z)).set(-d, y, 0, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z)).set(0, y, d,
                Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
        }
        self.prop(0, h + 1, 4, Props::TELESCOPE, 3);
        self.scope0.set(arr![0, h + 1, 4]);
        self.b.set(-2, 0, -1, Blocks::BED);
        self.b.set(2, 0, -1, Blocks::CHEST);
        self.chest0.set(arr![2, 0, -1]);
        self.prop(2, 0, 1, Props::TABLE, 0);
        self.b.set(2, 1, 1, Blocks::LANTERN);
        self.prop(-2, 0, 1, Props::BARREL, 1);
        self.prop(5, 0, 4, Props::FISHRACK, 3);
        self.prop(-5, 0, 4, Props::CRATE, 3);
        self.prop(-4, 0, 5, Props::BARREL, 3);
        self.prop(-6, 0, 3, Props::LAMPPOST, 3);
        self.lives(Job::FISHER, -1, 0, -1, 4, 0, 5, 3);
        self.lives(Job::STARGAZER, -1, 0, 0, 0, h + 1, 3, 3);
    }
    // ------------------------------------------------------------ people of the road and of the fields
    pub fn field(&self, x0: i32, z0: i32, x1: i32, z1: i32, crop: i32) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let e: bool = x == x0 || x == x1 || z == z0 || z == z1;
                let q: Arr<i32> = self.spin_4(x, 0, z, 0);
                let y: i32 = self.g.ground_y(q[0] as f64 + 0.5, q[2] as f64 + 0.5);
                if e {
                    if !(z == z1 && x == (x0 + x1) / 2) { self.f.peek().paint(q[0], y, q[2], 0, Blueprint::sh(self.beam.get(), Blocks::S_FENCE), 0); }
                    continue;
                }
                let furrow: bool = (z - z0) % 3 == 0;
                self.f.peek().paint(q[0], y, q[2], Blocks::TILTH, if furrow { 0 } else if x == (x0 + x1) / 2 && z == (z0 + z1) / 2 + ((z0
                    + z1) / 2 - z0) % 3 % 2 { Props::at_3(Props::SCARECROW, 3, self.dye_a.get()) } else { crop }, 0);
            }
        }
    }
    pub fn road(&self, x0: i32, z0: i32, x1: i32, z1: i32) {
        let n: i32 = max((x1 - x0).abs(), (z1 - z0).abs());
        for i in 0..=n {
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let x: i32 = x0 + (x1 - x0) * i / max(1, n) + dx;
                    let z: i32 = z0 + (z1 - z0) * i / max(1, n) + dz;
                    if self.g.N.hash(self.site.x.get() + x, self.site.z.get() + z, 779) < 0.8 {
                        let q: Arr<i32> = self.spin_4(x, 0, z, 0);
                        self.f.peek().paint(q[0], self.g.ground_y(q[0] as f64 + 0.5, q[2] as f64 + 0.5), q[2], Blocks::PATH, 0, 0);
                    }
                }
            }
        }
    }
    pub fn farm(&self) {
        self.house(Job::MILLER, -7, 2, 0);
        self.house(Job::FARMER, 8, 3, 0);
        self.road(-7, 4, 8, 5);
        self.road(0, 5, 0, 17);
        let crop: Arr<i32> = arr![Props::WHEAT, Props::CABBAGE, Props::PUMPKIN, Props::CARROT];
        let a: i32 = self.r.set_next(4);
        self.field(-16, 7, -3, 17, crop[a]);
        self.field(3, 7, 16, 17, crop[(a + 1 + self.r.set_next(3)) % 4]);
        self.prop(0, 0, -8, Props::HAY, 3);
        self.prop(1, 0, -9, Props::HAY, 3);
        self.prop(-1, 0, -7, Props::HAY, 0);
        self.prop(1, 0, 4, Props::LAMPPOST, 3);
        self.prop(-2, 0, 4, Props::TROUGH, 3);
        for i in 0..3 { self.prop(13 + i % 2, 0, -3 - i, Props::HIVE, 3); }
        self.words(&Arr::<i32>::new(0));
    }
    pub fn inn(&self) {
        let p: Ref<houses::Plan> = self.house(Job::INNKEEPER, 0, 1, 0);
        self.road(0, 2, 0, 13);
        self.prop(-3, 0, 5, Props::LAMPPOST, 3);
        self.prop(3, 0, 9, Props::LAMPPOST, 3);
        self.prop(4, 0, 4, Props::TABLE, 3);
        self.prop_6(5, 0, 4, Props::CHAIR, 0, self.dye_a.get());
        self.prop_6(3, 0, 4, Props::CHAIR, 1, self.dye_b.get());
        self.prop(-5, 0, 4, Props::BARREL, 3);
        self.prop(-6, 0, 4, Props::BARREL, 3);
        self.prop(-5, 1, 4, Props::CANDLES, 3);
        self.house(Job::MERCHANT, -9, 8, 3);
        self.put(&Blueprint::well(), 9, 0, 8, 0);
        self.prop(9, 0, 2, Props::HAY, 3);
        self.prop(10, 0, 2, Props::TROUGH, 3);
        for x in 8..=12 { self.b.set(x, 0, 3, Blueprint::sh(self.beam.get(), Blocks::S_FENCE)); }
        self.lives(Job::BARD, 0, 4, -4, 5, 0, 6, 3);
        self.b.set(0, 4, -5, Blocks::BED);
    }
    pub fn shroom(&self) {
        let q: f64 = 3.7;
        let h: i32 = 6;
        let cut: Arr<Arr<i32>> = arr![arr![0, 1]];
        for y in -3_i32..=14 {
            for z in -10_i32..=10 {
                for x in -10_i32..=10 {
                    let w: f64 = self.g.N.n3(x as f64 * 0.16 + self.site.x.get() as f64, y as f64 * 0.16, z as f64 * 0.16) * 0.35;
                    let d: f64 = hypot(x as f64, z as f64);
                    let a: f64 = (z as f64).atan2(x as f64);
                    let foot: f64 = hpcore::exact::exp(-max(0, y + 1) as f64 * 0.5) * (1.1 + 0.5 * hpcore::exact::cos(a * 5.));
                    let mut stem: f64 = if y > h + 1 { -9. } else { min(q + foot + w - d, d - (q - 1.35)) };
                    if y < 0 { stem = q + foot + w - d; }
                    let cy: f64 = h as f64 + 1.2;
                    let up: f64 = (y as f64 - cy) / 6.3;
                    let rr: f64 = d / 8.6;
                    let mut cap: f64 = (1. - (rr * rr + up * up).sqrt()) * 5.6 + w;
                    if (y as f64) < cy - 0.6 { cap = min(cap, y as f64 - cy + 1.6 + d * 0.05); }
                    let hollow: f64 = (1. - (hpcore::exact::pow(d / 6.1, 2.) + hpcore::exact::pow((y as f64 - cy - 0.6) / 4., 2.)).sqrt()) * 4.;
                    if y as f64 > cy { cap = min(cap, -hollow); }
                    let v: f64 = max(stem, cap);
                    if v <= -1. { continue; }
                    let door: bool = z > 1 && x.abs() <= 1 && y >= 0 && y < 3;
                    let win: bool = y >= h + 3 && y <= h + 4 && d > 4.5 && (x.abs() < 1 || z.abs() < 1);
                    let hole: bool = x.abs() < 1 && z == -2 && y >= 0 && y as f64 <= cy + 1.;
                    if door || win || hole && y > h { continue; }
                    let id: i32 = if stem > cap { Blocks::STEMFLESH } else if self.g.N.n2(a * 2.2 + 9., y as f64 * 0.45) > 0.28
                        && y as f64 > cy { Blocks::STEMFLESH } else { Blocks::CAPFLESH };
                    let p: Arr<i32> = self.spin_4(x, y, z, 0);
                    self.f.peek().add(p[0], p[1], p[2], id, round(clamp(v, -0.99, 1.) * 127.) as i32 | 1);
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in 0..3 { self.b.set(s, y, 4, Blueprint::sh(self.beam.get(), Blocks::S_PILLAR)); }
        }
        self.b.set(-1, 3, 4, self.beam.get()).set(0, 3, 4, self.beam.get()).set(1, 3, 4, self.beam.get());
        self.b.set(0, 2, 4, self.beam.get());
        Blueprint::door(&self.b, 0, 0, 4, 3);
        self.b.set(0, -1, 4, Blocks::COBBLE).set(0, -1, 5, Blocks::COBBLE);
        for z in -2..=2 {
            for x in -2..=2 { self.b.set(x, -1, z, Blocks::P_BIRCH); }
        }
        for z in -5..=5 {
            for x in -5..=5 {
                if hypot(x as f64, z as f64) < 5.4 { self.b.set(x, h + 1, z, if x == 0 && z == -2 { Blocks::AIR } else { Blocks::P_BIRCH }); }
            }
        }
        self.ladder(0, -2, 0, h + 1, 2);
        self.prop(2, 0, 0, Props::CAULDRON, 0);
        self.prop(-2, 0, 0, Props::BOTTLES, 1);
        self.prop(2, 0, 1, Props::TABLE, 0);
        self.b.set(2, 1, 1, Blocks::LANTERN).set(-2, 0, 1, Blocks::SHELF).set(-2, 1, 1, Blocks::SHELF);
        self.prop_6(0, 0, 0, Props::RUG, 3, self.dye_a.get());
        self.b.set(-3, h + 2, 1, Blocks::BED);
        self.prop(-3, h + 2, -1, Props::SHRUB, 1);
        self.b.set(3, h + 2, 1, Blocks::SHELF).set(3, h + 3, 1, Blocks::LANTERN);
        self.b.set(3, h + 2, -1, Blocks::CHEST);
        self.chest0.set(arr![3, h + 2, -1]);
        self.prop_6(0, h + 2, 2, Props::RUG, 3, self.dye_b.get());
        self.prop_6(2, 1, 5, Props::SIGN, 3, 6);
        self.prop(-3, 0, 6, Props::LAMPPOST, 3);
        self.lives(Job::HERBALIST, -2, h + 2, 1, 1, 0, 0, 1);
        for i in 0_i32..26 {
            let a: f64 = self.r.next() * 6.283;
            let d: f64 = 6. + self.r.next() * 4.5;
            let x: i32 = round(hpcore::exact::cos(a) * d) as i32;
            let z: i32 = round(hpcore::exact::sin(a) * d) as i32;
            if x.abs() < 2 && z > 0 { continue; }
            let p: Arr<i32> = self.spin_4(x, 0, z, 0);
            self.f.peek().paint(p[0], self.g.ground_y(p[0] as f64 + 0.5, p[2] as f64 + 0.5), p[2], 0,
                if self.r.next() < 0.3 { Blocks::GLOWCAP } else if self.r.next() < 0.5 { Blocks::MUSHROOM } else { Blocks::FERN }, 0);
        }
    }
    pub fn villa(&self) {
        let w: i32 = 13;
        for z in -w..=w {
            for x in -w..=w {
                let e: bool = x.abs() == w || z.abs() == w;
                let way: bool = x.abs() <= 1 && z > -2;
                self.b.set(x, -1, z, if e { Blocks::BR_STONE } else if way && z & 1 == 0 { Blocks::MARBLE } else { Blocks::GRASS | Blocks::PLACED });
                if e && !(z == w && x.abs() <= 2) {
                    let post: bool = (x + z) % 6 == 0;
                    self.b.set(x, 0, z, Blocks::BR_STONE).set(x, 1, z, if post { Blocks::LOG_CHERRY } else { Blocks::PLASTER }).set(x, 2, z,
                        Blueprint::sh(Blocks::ROOF_TEAL, Blocks::S_SLAB));
                }
            }
        }
        // the gate: two posts and two beams
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 3, 0, w, Blocks::BR_SLATE);
            for y in 1..6 { self.b.set(s * 3, y, w, Blueprint::sh(Blocks::LOG_CHERRY, Blocks::S_PILLAR)); }
            self.prop(s * 3, 0, w - 2, Props::LAMPPOST, 3);
        }
        for x in -4_i32..=4 {
            self.b.set(x, 6, w, Blueprint::sh(Blocks::ROOF_RED, if x.abs() == 4 { Blocks::S_SLAB_TOP } else { Blocks::S_CUBE }));
            if x.abs() <= 3 { self.b.set(x, 4, w, Blocks::LOG_CHERRY); }
        }
        self.b.set(-5, 7, w, Blueprint::sh(Blocks::ROOF_RED, Blocks::S_SLAB)).set(5, 7, w, Blueprint::sh(Blocks::ROOF_RED, Blocks::S_SLAB));
        self.prop_6(0, 5, w, Props::SIGN, 3, 2);
        // the house: two roofs, the lower one wide enough to sit under
        for z in -11_i32..=-3 {
            for x in -7_i32..=7 {
                self.b.set(x, -1, z, Blocks::BR_STONE);
                self.b.set(x, 0, z, if x.abs() == 7 || z == -11 || z == -3 { Blueprint::sh(Blocks::MARBLE, Blocks::S_SLAB) } else { Blocks::P_CHERRY });
            }
        }
        for x in -1..=1 {
            self.b.set(x, 0, -2, Blueprint::sh(Blocks::MARBLE, Blocks::S_SLAB)).set(x, -1, -2, Blocks::BR_STONE);
        }
        for y in 1_i32..=3 {
            for z in -10_i32..=-5 {
                for x in -5_i32..=5 {
                    let ex: bool = x.abs() == 5;
                    let ez: bool = z == -10 || z == -5;
                    if !ex && !ez {
                        self.b.set(x, y, z, Blocks::AIR);
                        continue;
                    }
                    let post: bool = ex && ez || !ex && x.abs() == 2;
                    self.b.set(x, y, z, if post { Blocks::LOG_CHERRY } else if y == 2 { Blueprint::sh(Blocks::GLASS,
                        if ex { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else if y == 1 { Blocks::P_BIRCH } else { Blocks::PLASTER });
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in arr![-11, -3].iter() {
                for y in 1..4 { self.b.set(s * 6, y, z, Blueprint::sh(Blocks::LOG_CHERRY, Blocks::S_PILLAR)); }
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in 1..4 { self.b.set(s * 2, y, -3, Blueprint::sh(Blocks::LOG_CHERRY, Blocks::S_PILLAR)); }
        }
        Blueprint::door(&self.b, 0, 1, -5, 3);
        self.b.set(0, 3, -5, Blocks::LOG_CHERRY);
        Blueprint::hip(&self.b, -7, 7, -11, -3, 4, Blocks::ROOF_TEAL, true);
        for y in 7_i32..=9 {
            for z in -9_i32..=-5 {
                for x in -4_i32..=4 {
                    let e: bool = x.abs() == 4 || z == -9 || z == -5;
                    let cor: bool = x.abs() == 4 && (z == -9 || z == -5);
                    self.b.set(x, y, z, if cor { Blocks::LOG_CHERRY } else if e {
                        if y == 8 && x & 1 == 0 { Blueprint::sh(Blocks::GLASS, if x.abs() == 4 { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else { Blocks::PLASTER }
                    } else { Blocks::AIR });
                }
            }
        }
        for z in -8..=-6 {
            for x in -3..=3 { self.b.set(x, 6, z, Blocks::P_CHERRY); }
        }
        Blueprint::hip(&self.b, -4, 4, -9, -5, 10, Blocks::ROOF_TEAL, true);
        self.prop(0, 1, -7, Props::TABLE, 3);
        self.prop_6(0, 2, -7, Props::VASES, 3, self.dye_a.get());
        self.prop_6(-1, 1, -7, Props::RUG, 3, self.dye_a.get());
        self.prop_6(1, 1, -7, Props::RUG, 3, self.dye_a.get());
        self.prop(4, 1, -9, Props::CAULDRON, 0);
        self.b.set(-4, 1, -9, Blocks::BED).set(-4, 1, -7, Blocks::BED).set(4, 1, -7, Blocks::SHELF).set(4, 2, -7, Blocks::LANTERN);
        self.prop_6(-4, 1, -6, Props::VASES, 1, 6);
        self.prop(3, 1, -9, Props::BOTTLES, 3);
        self.b.set(2, 1, -9, Blocks::CHEST);
        self.chest0.set(arr![2, 1, -9]);
        self.prop(4, 1, -6, Props::HARP, 0);
        for s in (-1..=1).step_by(2) { self.b.set(s * 2, 3, -2, Blocks::LANTERN); }
        // the garden: a pond with a little bridge, stones, blossom
        for z in 1..=9 {
            for x in 4..=11 {
                let d: f64 = hypot((x as f64 - 7.5) / 3.7, (z - 5) as f64 / 4.2);
                if d < 1. {
                    self.b.set(x, -1, z, if d > 0.8 { Blocks::COBBLE } else { Blocks::WATER }).set(x, -2, z,
                        if d > 0.8 { Blocks::COBBLE } else { Blocks::SAND | Blocks::PLACED });
                }
                if d < 0.7 && self.r.next() < 0.22 { self.b.set(x, 0, z, Blocks::LILY); }
            }
        }
        for x in 4..=11 {
            self.b.set(x, if x == 4 || x == 11 { 0 } else { 0 }, 5, Blueprint::sh(Blocks::P_CHERRY, if x == 4
                || x == 11 { Blocks::S_SLAB } else { Blocks::S_SLAB_TOP }));
        }
        self.tree(-8, 4, Blocks::LOG_CHERRY, Blocks::L_CHERRY, 5);
        self.tree(10, -9, Blocks::LOG_CHERRY, Blocks::L_CHERRY, 4);
        self.tree(-10, -8, Blocks::LOG_CHERRY, Blocks::L_CHERRY, 5);
        self.prop(-4, 0, 8, Props::STATUE, 1);
        for i in 0..190 {
            let x: i32 = self.r.set_next(25) - 12;
            let z: i32 = self.r.set_next(25) - 12;
            if self.b.get(x, 0, z) == 0 && self.b.get(x, -1, z) == Blocks::GRASS | Blocks::PLACED {
                self.b.set(x, 0, z, arr![Blocks::FL_WHITE, Blocks::FL_RED, Blocks::TALLGRASS, Blocks::TALLGRASS, Blocks::FL_BLUE,
                    Blocks::FERN][self.r.set_next(6)]);
            }
        }
        self.lives(Job::INNKEEPER, -3, 1, -9, 1, 1, -8, 2);
        self.lives(Job::BARD, -3, 1, -7, -4, 0, 3, 1);
        self.seat0.set(arr![1., 1., -8., 0.]);
    }
    pub fn shrine(&self) {
        let m: i32 = if self.site.bio.get() == 4 || self.site.bio.get() == Gen::BADLANDS { Blocks::BR_SAND } else { Blocks::BR_MOSSY };
        let q: i32 = if m == Blocks::BR_SAND { Blocks::BR_CLAY } else { Blocks::COBBLE };
        let half: Arr<i32> = arr![12, 9, 6, 4];
        for t in 0_i32..4 {
            for y in t * 3 - 1..t * 3 + 2 {
                {
                    let mut z: i32 = -half[t];
                    while z <= half[t] {
                        {
                            let mut x: i32 = -half[t];
                            while x <= half[t] {
                                'c1: {
                                    let e: i32 = max(x.abs(), z.abs());
                                    if t < 3 && e < half[t + 1] - 1 && y > t * 3 + 9 { break 'c1; }
                                    let lip: bool = y == t * 3 + 1 && e == half[t];
                                    if x.abs() == half[t] && z.abs() == half[t] && y > t * 3 {
                                        self.b.set(x, y, z, if y == t * 3 + 1 { Blocks::RUNESTONE } else { m });
                                        break 'c1;
                                    }
                                    self.b.set(x, y, z, if lip { q } else if self.g.N.hash(self.site.x.get() + x * 3 + y, self.site.z.get() + z * 5 + y * 9,
                                        780) < 0.16 { q } else { m });
                                }
                                x += 1;
                            }
                        }
                        z += 1;
                    }
                }
            }
        }
        for k in 0_i32..11 {
            for x in -2_i32..=2 {
                let z: i32 = 14 - k;
                let y: i32 = k;
                let rail: bool = x.abs() == 2;
                self.b.set(x, y, z, if rail { q } else { Blueprint::sh(m, Blocks::S_STAIR + 3) });
                for v in -1..y { self.b.set(x, v, z, m); }
                if !rail {
                    for v in 1..4 { self.b.set(x, y + v, z, Blocks::AIR); }
                }
                if rail && k % 3 == 2 { self.prop(x, y + 1, z, Props::BRAZIER, 3); }
            }
        }
        let y0: i32 = 11;
        for s in (-1..=1).step_by(2) {
            for z in (-3..=3).step_by(6) {
                for y in 0..5 {
                    self.b.set(s * 3, y0 + y, z, if y == 0 || y == 4 { Blocks::RUNESTONE } else { Blueprint::sh(m, Blocks::S_PILLAR) });
                }
            }
        }
        for z in -4_i32..=4 {
            for x in -4_i32..=4 {
                let e: i32 = max(x.abs(), z.abs());
                if self.g.N.hash(self.site.x.get() + x, self.site.z.get() + z, 781) < 0.12 { continue; }
                self.b.set(x, y0 + 5, z, if e == 4 { Blueprint::sh(q, Blocks::S_SLAB_TOP) } else { m });
                if e < 4 {
                    self.b.set(x, y0 + 6, z, if e == 3 { Blueprint::sh(q, Blocks::S_SLAB) } else if e < 2 { Blocks::RUNESTONE } else { m });
                }
            }
        }
        self.b.set(0, y0, -1, Blocks::CHEST);
        self.chest0.set(arr![0, y0, -1]);
        self.prop_6(-2, y0, -2, Props::LECTERN, 1, 6);
        self.book0.set(arr![-2, y0, -2]);
        self.prop(2, y0, -2, Props::STATUE, 3);
        self.b.set(0, y0 + 4, 0, Blocks::LANTERN);
        for s in (-1..=1).step_by(2) {
            self.prop(s * 4, 0, 14, Props::STATUE, 3);
            self.b.set(s * 4, -1, 14, m);
        }
        let dry: bool = m == Blocks::BR_SAND;
        if !dry {
            for t in 0_i32..3 {
                for i in 0_i32..26 {
                    let s: i32 = self.r.set_next(4);
                    let k: i32 = self.r.set_next(half[t] * 2) - half[t];
                    let d: i32 = half[t] + (half[t + 1] - half[t]) / 2;
                    let x: i32 = if s == 0 { -d } else if s == 1 { d } else { k };
                    let z: i32 = if s == 2 { -d } else if s == 3 { d } else { k };
                    if z > 0 && x.abs() < 4 || self.b.get(x, t * 3 + 2, z) != 0 { continue; }
                    self.b.set(x, t * 3 + 2, z, if self.r.next() < 0.4 { Blocks::FERN } else if self.r.next() < 0.3 { Blocks::FL_WHITE } else { Blocks::TALLGRASS });
                }
            }
            for s in 0..4 {
                for t in 0..4 {
                    {
                        let mut k: i32 = -half[t] + 1;
                        while k < half[t] {
                            'c2: {
                                let n: f64 = self.g.N.n2(k as f64 * 0.3 + (s * 20) as f64 + (t * 50) as f64, (self.site.seed.get() % 90) as f64);
                                if n < 0.1 { break 'c2; }
                                let d: i32 = half[t] + 1;
                                let x: i32 = if s == 0 { -d } else if s == 1 { d } else { k };
                                let z: i32 = if s == 2 { -d } else if s == 3 { d } else { k };
                                {
                                    let mut y: i32 = t * 3 + 1;
                                    while y >= t * 3 - (if t == 0 { 0 } else { 1 }) + (if n > 0.3 { 0 } else { 1 }) {
                                        if self.b.get(x, y, z) == 0 { self.prop(x, y, z, Props::IVY, s); }
                                        y -= 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            self.tree(-8, -8, Blocks::LOG_OAK, Blocks::L_JUNGLE, 6);
        }
        self.foe(-4., 0., 16., 0.);
        self.foe(4., 0., 16., 0.);
        self.foe(6., 5., 7., 0.);
        self.foe(-6., 5., 7., 0.);
        self.foe(0., y0 as f64, 2., 0.);
        self.words(&arr![self.r.set_next(Mob::st().NAMES.len()), 11 + self.r.set_next(4)]);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Type(pub i16);
#[derive(Default)]
pub struct TypeData {
    pub label: Fin<Str>,
    pub reach: Fin<i32>,
    pub rough: Fin<f64>,
    /// Who rules a lair, or null for a building.
    pub lord: Fin<actor::Kind>,
    pub about: Fin<Str>,
    pub lords: Fin<Arr<Str>>,
    pub names: Fin<Arr<Str>>,
    pub bios: Fin<Arr<i32>>,
}
rt::kinds!(Type, TypeData, TypeStatics, "hp.Place.Type", ["CASTLE", "FALLEN", "WATCH", "LIGHT", "FARM", "INN", "SHROOM", "VILLA", "SHRINE", "HEARTH", "STONE",
    "MAZE", "STRONG", "HOLLOW", "MIRE", "MOUND", "GROVE", "TOLL", "TOMB", "CLOISTER", "CRAG", "BELFRY", "BRIAR", "WRECK", "RIME", "MOONRING", "ACRE", "RAGS",
    "CHAPEL", "DEEPWELL", "FORSAKEN"]);
/// What all of `Type` share.
#[derive(Default)]
pub struct TypeStatics { pub all: rt::shared::Kinds<Type, TypeData>, }
static TYPE_STATICS: rt::shared::Statics<TypeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Type {
    pub const CASTLE: Type = Type(0);
    pub const FALLEN: Type = Type(1);
    pub const WATCH: Type = Type(2);
    pub const LIGHT: Type = Type(3);
    pub const FARM: Type = Type(4);
    pub const INN: Type = Type(5);
    pub const SHROOM: Type = Type(6);
    pub const VILLA: Type = Type(7);
    pub const SHRINE: Type = Type(8);
    // the homes of the great creatures, see Lair. New ones go to the end: worlds remember places by their number
    pub const HEARTH: Type = Type(9);
    pub const STONE: Type = Type(10);
    pub const MAZE: Type = Type(11);
    pub const STRONG: Type = Type(12);
    pub const HOLLOW: Type = Type(13);
    pub const MIRE: Type = Type(14);
    pub const MOUND: Type = Type(15);
    pub const GROVE: Type = Type(16);
    pub const TOLL: Type = Type(17);
    pub const TOMB: Type = Type(18);
    pub const CLOISTER: Type = Type(19);
    pub const CRAG: Type = Type(20);
    pub const BELFRY: Type = Type(21);
    pub const BRIAR: Type = Type(22);
    pub const WRECK: Type = Type(23);
    pub const RIME: Type = Type(24);
    pub const MOONRING: Type = Type(25);
    pub const ACRE: Type = Type(26);
    pub const RAGS: Type = Type(27);
    pub const CHAPEL: Type = Type(28);
    /// The village of the lizard folk, under the ground, see Deepwell.
    pub const DEEPWELL: Type = Type(29);
    /// A village nobody lives in any more, see Forsaken.
    pub const FORSAKEN: Type = Type(30);
    #[inline]
    pub fn st() -> &'static TypeStatics { TYPE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TypeStatics) {
        st.all.make(31, Type);
        Type::CASTLE.construct(&s!("Castle"), 30, 5.);
        Type::FALLEN.construct(&s!("Fallen castle"), 30, 5.);
        Type::WATCH.construct(&s!("Watchtower"), 7, 4.);
        Type::LIGHT.construct(&s!("Lighthouse"), 7, 5.);
        Type::FARM.construct(&s!("Mill and fields"), 19, 2.4);
        Type::INN.construct(&s!("Wayside inn"), 14, 2.4);
        Type::SHROOM.construct(&s!("Mushroom house"), 10, 2.6);
        Type::VILLA.construct(&s!("Tea house"), 16, 2.6);
        Type::SHRINE.construct(&s!("Stepped shrine"), 14, 4.);
        Type::HEARTH.construct_8(&s!("Ogre camp"), 12, 3., actor::Kind::OGRE, &s!("Smoke, bones and snoring"),
            &s!("Grumblegut;Old Thunderbelly;Mother Knuckle"), &s!("%'s Hearth;The Big Fire;Marrowfield"), &arr![0, 1, 2, 5, 19]);
        Type::STONE.construct_8(&s!("Troll stone"), 12, 4., actor::Kind::TROLL, &s!("Something breathes under the slab"),
            &s!("Mossback;Grandfather Drip;Undertuft"), &s!("The Leaning Stone;%'s Slab;Undermoss"), &arr![1, 2, 7, 8, 15]);
        Type::MAZE.construct_8(&s!("Hedge labyrinth"), 13, 2.6, actor::Kind::BULL, &s!("The hedges have grown over the way out"),
            &s!("The Gardener;Asterhorn;He Who Turns Left"), &s!("The %ish Labyrinth;Gardens of %;The Long Way"), &arr![0, 3, 19]);
        Type::STRONG.construct_8(&s!("Broken strongroom"), 10, 3., actor::Kind::WIDOW, &s!("Iron walls, iron webs"),
            &s!("The Clockmaker's Widow;Madam Rivet;Black Bobbin"), &s!("%'s Strongroom;The Iron Bank;Bobbin Vault"), &arr![2, 5, 8, 17]);
        Type::HOLLOW.construct_8(&s!("Glass hollow"), 13, 4., actor::Kind::BASILISK, &s!("The statues were not always statues"),
            &s!("Glimmergaze;The Last Look;Prism"), &s!("The Glass Hollow;%'s Mirror;Gazers' Rest"), &arr![4, 17]);
        Type::MIRE.construct_8(&s!("Mire pool"), 13, 2.4, actor::Kind::TOAD, &s!("Warm water and slow bubbles"), &s!("Old Bellows;Lord Gulp;The Croak"),
            &s!("%'s Pool;Gulpwater;The Slow Pond"), &arr![14, 6]);
        Type::MOUND.construct_8(&s!("Old barrow"), 14, 4., actor::Kind::WRAITH, &s!("The king still keeps his sword. Barrow boars guard his tomb"),
            &s!("King Aldren;King Oswin;King Rowan"), &s!("Barrow of King %;The Kingsmound;%'s Barrow"), &arr![0, 5, 15, 19]);
        Type::GROVE.construct_8(&s!("Rooted grove"), 13, 4., actor::Kind::COLOSSUS, &s!("The trees lean in to listen"),
            &s!("Elder Knot;Bough-of-All;Slowheart"), &s!("The %wood Ring;Heart of %;Where Roots Meet"), &arr![1, 16, 6]);
        Type::TOLL.construct_8(&s!("Toll bridge"), 13, 2.6, actor::Kind::TOLLKEEPER, &s!("Nobody crosses for free"),
            &s!("The Last Collector;Pennyless Pell;Exact Change"), &s!("%'s Crossing;The Toll at %;Pennybridge"), &arr![0, 2, 5, 3]);
        Type::TOMB.construct_8(&s!("Vesper tomb"), 13, 3., actor::Kind::LICH, &s!("The lamps are lit, but nobody lives here"),
            &s!("Archivist Vesper;Canon Dusk;The Ninth Reader"), &s!("Tomb of %;The Evening House;%'s Vigil"), &arr![2, 15, 18, 8]);
        Type::CLOISTER.construct_8(&s!("Drowned cloister"), 14, 2.8, actor::Kind::HYDRA, &s!("The spring took the abbey back"),
            &s!("Sister Triad;The Three Abbots;Deepmother"), &s!("%'s Cloister;The Drowned Abbey;Springhold"), &arr![1, 6, 14]);
        Type::CRAG.construct_8(&s!("Manticore crag"), 13, 5., actor::Kind::MANTICORE, &s!("Something watches from above"),
            &s!("Sandmane;The Crowned Sting;Duskroar"), &s!("%'s Crag;Sting Rock;The High Seat"), &arr![4, 5, 17]);
        Type::BELFRY.construct_8(&s!("Broken belfry"), 12, 4., actor::Kind::DRAKE, &s!("The bell rings when it lands"),
            &s!("Clapperwing;Vesperclaw;Old Ringer"), &s!("%'s Belfry;The Crooked Bell;Ringer's Roost"), &arr![0, 8, 9, 19]);
        Type::BRIAR.construct_8(&s!("Briar hut"), 12, 3., actor::Kind::HAG, &s!("The hut has legs, and the hedge has teeth"),
            &s!("Granny Thistle;Auntie Bramble;Nan Nettle"), &s!("Granny's Garden;%'s Thicket;The Hut That Waits"), &arr![1, 14, 16]);
        Type::WRECK.construct_8(&s!("Shipwreck"), 14, 3., actor::Kind::SALT, &s!("The captain still counts the cargo"),
            &s!("Captain Brine;Bosun Barnacle;Admiral Ebb"), &s!("Wreck of the %;The Merry %;Last Tide"), &arr![10]);
        Type::RIME.construct_8(&s!("Rime den"), 13, 4., actor::Kind::LYNX, &s!("The cold has claws here"), &s!("Whitewhisper;Frostmother;Palepaw"),
            &s!("The Rime Den;%'s Teeth;Whisperice"), &arr![7, 9]);
        Type::MOONRING.construct_8(&s!("Moon ring"), 13, 2.8, actor::Kind::MOON, &s!("The moon looks smaller from in here"),
            &s!("The Pale Appetite;Crescent;Lampless"), &s!("The % Ring;Second Moon;Ring of %"), &arr![3, 18, 16]);
        Type::ACRE.construct_8(&s!("Quiet acre"), 14, 2.6, actor::Kind::SEXTON, &s!("Rows of names, and one grave too many"),
            &s!("Brother Spade;The Patient Sexton;Old Sixfeet"), &s!("%'s Acre;The Quiet Acre;Lastgarden"), &arr![0, 2, 15, 19]);
        Type::RAGS.construct_8(&s!("Rag den"), 12, 3., actor::Kind::GUTTER, &s!("Everything here belonged to somebody"),
            &s!("King Pocket;The Fence;Queen Oddment"), &s!("The Rag Court;%'s Leavings;Pickpocket Hall"), &arr![5, 19, 3, 2]);
        Type::CHAPEL.construct_8(&s!("Candle chapel"), 13, 3., actor::Kind::WAX, &s!("Every candle was a prayer"),
            &s!("Mother Tallow;The Dripping Prior;Wickfather"), &s!("Chapel of %;The Candle House;%'s Mercy"), &arr![3, 8, 2, 18]);
        Type::DEEPWELL.construct_8(&s!("Lizard village"), 30, 5., actor::Kind::NULL, &s!("Black stone, blue light and running water"), &s!(""),
            &s!("Deepwell;Under%;%well;The % Cistern;Low %;Five Stones"), &Arr::<i32>::new(0));
        Type::FORSAKEN.construct(&s!("Forsaken village"), 27, 6.5);
    }
    pub fn construct(self, l: &Str, r: i32, q: f64) {
        self.construct_8(l, r, q, actor::Kind::NULL, &s!(""), &s!(""), &s!(""), &Arr::<i32>::new(0));
    }
    pub fn construct_8(self, l: &Str, r: i32, q: f64, k: actor::Kind, a: &Str, who: &Str, n: &Str, bio: &Arr<i32>) {
        Fin::init(&self.label, l.clone());
        Fin::init(&self.reach, r);
        Fin::init(&self.rough, q);
        Fin::init(&self.lord, k);
        Fin::init(&self.about, a.clone());
        Fin::init(&self.lords, who.split(&s!(";")));
        Fin::init(&self.names, n.split(&s!(";")));
        Fin::init(&self.bios, bio.clone());
    }
    pub fn castle(self) -> bool { self == Type::CASTLE || self == Type::FALLEN }
}

#[derive(Default)]
#[repr(C)]
pub struct Site {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub seed: Var<i32>,
    pub bio: Var<i32>,
    pub turns: Var<i32>,
    pub type_: Var<Type>,
    pub name: Var<Str>,
    pub state: Var<Ref<planet::State>>,
    pub key: Var<i64>,
}
impl rt::Obj for Site {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 341, name: "hp.Place$Site", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.type_, to);
        rt::cycles::see(&self.state, to);
    }
}
#[allow(dead_code)]
impl Site {
    pub fn new() -> Ref<Site> {
        let it = Ref::<Site>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

