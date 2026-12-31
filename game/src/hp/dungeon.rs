#[allow(unused_imports)]
use crate::prelude::*;

/// A place under the ground (or high above it) with a past: somebody built it, something went wrong, and those who live there now have a reason.
/// The plan is a walk over a grid of rooms: entrance, halls, a guard room, the keeper's hall behind bars, a vault behind the keeper, and
/// side rooms with stores and the heart, where the story can be ended without a fight.
#[derive(Default)]
#[repr(C)]
pub struct Dungeon {
    /// Tells it from all others, see Minds.
    pub number: Fin<i64>,
    /// Only in the six families of realms. exit: in front of the other way out, or null.
    pub acts: Fin<List<Ref<Act>>>,
    pub halls: Fin<List<Ref<Hall>>>,
    pub exit: Var<Arr<i32>>,
    /// One order in which the acts solve it: for the tests.
    pub answer: Var<Arr<i32>>,
    /// The landings behind the door, from the top.
    pub stairs: Fin<List<Arr<i32>>>,
    pub site: Fin<Ref<Site>>,
    pub dwellers: Fin<List<Ref<Dweller>>>,
    pub rooms: Fin<List<Ref<Room>>>,
    pub locks: Fin<List<Ref<Lock>>>,
    /// x, y, z: the heart, the lectern with the old pages, the chest of the vault, the place in front of the entrance.
    pub heart: Var<Arr<i32>>,
    pub book: Var<Arr<i32>>,
    pub vault: Var<Arr<i32>>,
    pub door: Var<Arr<i32>>,
    /// What the heart wants, and how many.
    pub gift: Var<i32>,
    pub gifts: Var<i32>,
    pub gift_word: Var<Str>,
    pub relic: Var<Str>,
    pub pages: Fin<Arr<Str>>,
    pub vol: Fin<Ref<Vol>>,
    pub links: Fin<List<Ref<Link>>>,
    pub g: Fin<Ref<Gen>>,
    pub r: Fin<Ref<noise::Rng>>,
    pub c: Fin<Ref<gen_::Col>>,
    pub type_: Fin<Type>,
    pub top: Fin<i32>,
    pub hollow: Var<Arr<f32>>,
    pub breed: Var<Breed>,
    // Preserve identity while this site is in play, even if its weak cache entry ages out.
    pub owner: Fin<Ref<gen_::Feature>>,
    // ------------------------------------------------------------ who lives here
    pub reach: Var<Set<i64>>,
    pub keeper: Var<Str>,
}
impl rt::Obj for Dungeon {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 194, name: "hp.Dungeon", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.acts, to);
        rt::cycles::see(&self.halls, to);
        rt::cycles::see(&self.exit, to);
        rt::cycles::see(&self.answer, to);
        rt::cycles::see(&self.stairs, to);
        rt::cycles::see(&self.site, to);
        rt::cycles::see(&self.dwellers, to);
        rt::cycles::see(&self.rooms, to);
        rt::cycles::see(&self.locks, to);
        rt::cycles::see(&self.heart, to);
        rt::cycles::see(&self.book, to);
        rt::cycles::see(&self.vault, to);
        rt::cycles::see(&self.door, to);
        rt::cycles::see(&self.pages, to);
        rt::cycles::see(&self.vol, to);
        rt::cycles::see(&self.links, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.type_, to);
        rt::cycles::see(&self.hollow, to);
        rt::cycles::see(&self.breed, to);
        rt::cycles::see(&self.owner, to);
        rt::cycles::see(&self.reach, to);
    }
}
/// What all of `Dungeon` share.
#[derive(Default)]
pub struct DungeonStatics {
    pub DX: Fin<Arr<i32>>,
    pub DZ: Fin<Arr<i32>>,
}
static DUNGEON_STATICS: rt::shared::Statics<DungeonStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Dungeon {
    pub const PLAIN: i32 = 0;
    pub const SORCERER: i32 = 1;
    pub const WARDEN: i32 = 2;
    pub const BOSS: i32 = 3;
    /// How far from its door a dungeon of realms may reach.
    pub const DEPTH: i32 = 122;
    pub const PITCH: i32 = 18;
    pub const REACH: i32 = 78;
    pub const NONE: i32 = 0x7fff;
    pub const CAVES: i32 = 560;
    pub const CELL: i32 = 640;
    #[inline]
    pub fn st() -> &'static DungeonStatics { DUNGEON_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DungeonStatics) {
        Fin::init(&st.DX, arr![-1, 1, 0, 0]);
        Fin::init(&st.DZ, arr![0, 0, -1, 1]);
    }
    // ------------------------------------------------------------ the plan
    /// The same dungeon as Rust planned it: Dungeon.numbers in build/dungeon.rs.
    pub fn new_4(g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) -> Ref<Dungeon> {
        let it = Ref::<Dungeon>::alloc(); it.construct_4(g, s, f, n); it
    }
    pub fn construct_4(&self, g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) {
        Fin::init(&self.number, Minds::number());
        Fin::init(&self.acts, List::new());
        Fin::init(&self.halls, List::new());
        self.answer.set(Arr::<i32>::new(0));
        Fin::init(&self.stairs, List::new());
        Fin::init(&self.dwellers, List::new());
        Fin::init(&self.rooms, List::new());
        Fin::init(&self.locks, List::new());
        Fin::init(&self.pages, Arr::<Str>::new(3));
        Fin::init(&self.links, List::new());
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.owner, f.clone());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.site, s.clone());
        Fin::init(&self.type_, s.type_.get());
        Fin::init(&self.r, Ref::NULL);
        f.dungeon.set(me(self));
        Fin::init(&self.vol, f.vol.get());
        Fin::init(&self.top, s.y.get() + 1);
        self.story(&n.set_i(4));
        self.heart.set(n.place());
        self.book.set(n.place());
        self.vault.set(n.place());
        self.door.set(n.place());
        for k in (1..=n.i()).rev() {
            let q: Ref<Room> = Room::new(n.i(), n.i(), Use::NULL);
            q.x.set(n.i());
            q.z.set(n.i());
            q.y.set(n.i());
            q.hx.set(n.i());
            q.hz.set(n.i());
            q.h.set(n.i());
            q.use_.set(Use::values()[n.i()]);
            for i in 0..4 { q.doors.set(i, n.i()); }
            self.rooms.add(q.clone());
        }
        for k in (1..=n.i()).rev() {
            let w: Ref<Dweller> = Dweller::new();
            w.x.set(n.d());
            w.y.set(n.d());
            w.z.set(n.d());
            w.kind.set(actor::Kind::values()[n.i()]);
            w.breed.set(Breed::values()[n.i()]);
            w.role.set(n.i());
            w.id.set(n.i());
            w.out.set(n.i() != 0);
            w.might.set(n.d());
            w.name.set(if w.role.get() == Dungeon::WARDEN { cat!(self.title(), " Warden") } else if w.role.get() == Dungeon::BOSS { self.keeper() } else { Str::NULL });
            self.dwellers.add(w.clone());
        }
        for k in (1..=n.i()).rev() {
            let o: Ref<Lock> = Lock::new();
            o.need.set(n.i() as i64);
            o.word.set(arr![s!("The bars to the deepest hall rise"), s!("The vault opens"), s!("The way to the top is open")][n.i()].clone());
            for i in (1..=n.i()).rev() { o.bars.add(n.set_i(4)); }
            self.locks.add(o.clone());
        }
        if !self.type_.get().vault() { return; }
        for k in (1..=n.i()).rev() { self.halls.add(Hall::new(n.i(), n.i(), n.i(), n.i(), n.i(), &n.text())); }
        for k in (1..=n.i()).rev() { self.acts.add(Act::new(&n.set_i(3), &n.set_i(3), &n.text())); }
        self.answer.set(n.set_i(n.i()));
        for k in (1..=n.i()).rev() { self.stairs.add(n.set_i(3)); }
        self.exit.set(n.place());
    }
    pub fn new(g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) -> Ref<Dungeon> {
        let it = Ref::<Dungeon>::alloc(); it.construct(g, s, f); it
    }
    pub fn construct(&self, g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) {
        Fin::init(&self.number, Minds::number());
        Fin::init(&self.acts, List::new());
        Fin::init(&self.halls, List::new());
        self.answer.set(Arr::<i32>::new(0));
        Fin::init(&self.stairs, List::new());
        Fin::init(&self.dwellers, List::new());
        Fin::init(&self.rooms, List::new());
        Fin::init(&self.locks, List::new());
        Fin::init(&self.pages, Arr::<Str>::new(3));
        Fin::init(&self.links, List::new());
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.owner, f.clone());
        Fin::init(&self.g, g.clone());
        Fin::init(&self.site, s.clone());
        Fin::init(&self.type_, s.type_.get());
        Fin::init(&self.r, noise::Rng::new(s.seed.get() * 31 + 7));
        f.x.set(s.x.get());
        f.y.set(s.y.get());
        f.z.set(s.z.get());
        f.keep_clear.set((if s.deep.get() { 0 } else { 17 }) as f64);
        f.dungeon.set(me(self));
        Fin::init(&self.top, s.y.get() + 1);
        self.breed.set(match self.type_.get() {
            Type::CRYPT => { Breed::GRAVE }
            Type::FORGE => { Breed::EMBER }
            Type::ICE => { Breed::FROST }
            Type::ROOTS => { Breed::MOSS }
            Type::CRYSTAL => { Breed::CRYSTAL }
            Type::TEMPLE => { Breed::TIDE }
            Type::TOWER => { Breed::STAR }
            _ => { Breed::PLAIN }
        });
        let mut face: i32 = self.r.set_next(4);
        if !s.town.peek().is_null() {
            let dx: f64 = (s.town.peek().x.get() - s.x.get()) as f64;
            let dz: f64 = (s.town.peek().z.get() - s.z.get()) as f64;
            face = if dx.abs() > dz.abs() { if dx < 0. { 0 } else { 1 } } else if dz < 0. { 2 } else { 3 };
        }
        // the way out looks at the town: 0 -x, 1 +x, 2 -z, 3 +z
        if s.deep.get() { face = self.widest(); }
        self.story(&arr![self.r.set_next(Mob::st().NAMES.len()), self.r.set_next(3), 60 + self.r.set_next(700), self.r.set_next(8)]);
        self.door.set(arr![s.x.get() + Dungeon::st().DX[face] * 9, self.top.get(), s.z.get() + Dungeon::st().DZ[face] * 9]);
        if self.type_.get() == Type::TOWER {
            Fin::init(&self.vol, Vol::new_6(s.x.get() - 9, self.top.get() - 4, s.z.get() - 9, s.x.get() + 9, self.top.get() + 66, s.z.get() + 9));
            self.tower(f, face);
        } else {
            self.walk(face);
            let mut x0: i32 = s.x.get() - 14;
            let mut x1: i32 = s.x.get() + 14;
            let mut z0: i32 = s.z.get() - 14;
            let mut z1: i32 = s.z.get() + 14;
            let mut y0: i32 = self.top.get();
            for q in self.rooms.look() {
                x0 = min(x0, q.x.get() - q.hx.get() - 4);
                x1 = max(x1, q.x.get() + q.hx.get() + 4);
                z0 = min(z0, q.z.get() - q.hz.get() - 4);
                z1 = max(z1, q.z.get() + q.hz.get() + 4);
                y0 = min(y0, q.y.get());
            }
            Fin::init(&self.vol, Vol::new_6(x0, y0 - 5, z0, x1, self.top.get() + (if self.type_.get().wild.get() { 13 } else if self.site.deep.get() { 11 } else { 0 }), z1));
            if self.type_.get().wild.get() { self.dig(face); } else { self.raise(f, face); }
        }
        f.vol.set(self.vol.clone());
        for q in self.rooms.look() {
            self.furnish(q);
            if !self.type_.get().wild.get() { self.age(q); }
        }
        self.people(f, face);
        if g.S.wilds.get() && !self.type_.get().wild.get() { Dressing::dress(g, &me(self), &self.vol); }
        self.hollow.set(Arr::NULL);
        self.reach.set(Set::NULL);
        let R: i32 = max(12, max(max(s.x.get() - self.vol.x0.get(), self.vol.x0.get() + self.vol.w.get() - s.x.get()), max(s.z.get() - self.vol.z0.get(),
            self.vol.z0.get() + self.vol.d.get() - s.z.get())));
        f.grow(s.x.get() - R, s.z.get() - R);
        f.grow(s.x.get() + R, s.z.get() + R);
    }
    // ------------------------------------------------------------ places
    /// The lair behind the trouble of a town: a few hundred steps away on the side its people point to.
    pub fn lair(g: &Ref<Gen>, t: &Ref<town::Site>, gx: i32, gz: i32) -> Ref<Site> {
        for i in 0..30 {
            let a: f64 = t.lair.get() + ((if i & 1 == 0 { 1 } else { -1 }) * (i / 5)) as f64 * 0.16;
            let d: f64 = t.radius.get() + 105. + (i * 37 % 5 * 33) as f64;
            let x: i32 = (t.x.get() as f64 + hpcore::exact::cos(a) * d) as i32;
            let z: i32 = (t.z.get() as f64 + hpcore::exact::sin(a) * d) as i32;
            if !Dungeon::fits(g, x, z) { continue; }
            let mut near: bool = false;
            for q in -1..=1 {
                for p in -1..=1 {
                    if p != 0 || q != 0 {
                        let o: Ref<town::Site> = g.site(gx + p, gz + q);
                        if !o.is_null() && hypot((o.x.get() - x) as f64, (o.z.get() - z) as f64) < d + 110. { near = true; }
                    }
                }
            }
            if near { continue; }
            let s: Ref<Site> = Site::new();
            s.town.set(t.clone());
            s.foe.set(t.foe.get());
            s.seed.set(t.seed.get() ^ 0x5bd1e995);
            let r: Ref<noise::Rng> = noise::Rng::new(s.seed.get());
            g.column(x as f64, z as f64, &g.c_c);
            let bio: i32 = g.c_c.bio.get();
            let cold: bool = bio == 7 || bio == 8;
            s.type_.set(match t.foe.get() {
                actor::Kind::WOLF => { Type::DEN }
                actor::Kind::BONELING => {
                    if cold { Type::ICE } else if bio == 4 || bio == Gen::MARSH || r.next() < 0.3 { Type::TEMPLE } else { Type::CRYPT }
                }
                actor::Kind::GLOB => { Type::ROOTS }
                _ => { if r.next() < 0.55 { Type::FORT } else { Type::MINE } }
            });
            s.might.set(min(1.3, 0.12 + t.size.get() as f64 * 0.13 + r.next() * 0.2 + hypot(x as f64, z as f64) / 16000.));
            return Dungeon::done(g, &s, x, z, &r);
        }
        Ref::NULL
    }
    /// Old places that trouble nobody because nobody lives near.
    pub fn wild(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        if g.N.hash(gx, gz, 730) > 0.74 { return Ref::NULL; }
        let r: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 731) * 4e9) as i64 as i32);
        'l1: for i in 0..9 {
            let x: i32 = ((gx as f64 + 0.1 + 0.8 * r.next()) * Dungeon::CELL as f64) as i32;
            let z: i32 = ((gz as f64 + 0.1 + 0.8 * r.next()) * Dungeon::CELL as f64) as i32;
            if x * x + z * z < 40000 || !Dungeon::fits(g, x, z) { continue; }
            let C: i32 = g.spacing();
            {
                let mut p: i32 = ((x as f64 - 560.) / C as f64).floor() as i32;
                while p as f64 <= ((x as f64 + 560.) / C as f64).floor() {
                    {
                        let mut q: i32 = ((z as f64 - 560.) / C as f64).floor() as i32;
                        while q as f64 <= ((z as f64 + 560.) / C as f64).floor() {
                            let o: Ref<Site> = g.deep(0, p, q);
                            if !o.is_null() && hypot((o.x.get() - x) as f64, (o.z.get() - z) as f64) < 175. { continue 'l1; }
                            q += 1;
                        }
                    }
                    p += 1;
                }
            }
            g.column(x as f64, z as f64, &g.c_c);
            let bio: i32 = if g.c_c.mm.get() > 0.3 { 9 } else { g.c_c.bio.get() };
            let l: Arr<Type> = match bio {
                7 | 8 => { arr![Type::ICE, Type::ICE, Type::CRYPT, Type::FORT, Type::TOWER] }
                9 => { arr![Type::MINE, Type::CRYSTAL, Type::FORGE, Type::TOWER, Type::CRYSTAL] }
                4 | 5 | Gen::BADLANDS => { arr![Type::TEMPLE, Type::HIVE, Type::FORGE, Type::MINE, Type::CRYPT, Type::TEMPLE] }
                1 | 6 | Gen::ELDER => { arr![Type::ROOTS, Type::ROOTS, Type::TEMPLE, Type::CRYPT, Type::CRYSTAL] }
                Gen::MARSH => { arr![Type::TEMPLE, Type::CRYPT, Type::ROOTS] }
                Gen::GLADE | 3 => { arr![Type::CRYSTAL, Type::ROOTS, Type::TOWER, Type::TEMPLE] }
                _ => { arr![Type::FORT, Type::CRYPT, Type::MINE, Type::TOWER, Type::FORGE, Type::CRYSTAL] }
            };
            let s: Ref<Site> = Site::new();
            s.type_.set(l[r.set_next(l.len())]);
            s.seed.set((r.next() * 2e9) as i32);
            if g.S.wilds.get() && g.N.hash(x, z, 795) < 0.15 { s.type_.set(Type::BUNKER); }
            s.foe.set(match s.type_.get() {
                Type::DEN => { actor::Kind::WOLF }
                Type::CRYPT | Type::TEMPLE | Type::ICE | Type::TOWER => { actor::Kind::BONELING }
                Type::FORT | Type::MINE => { actor::Kind::GRUK }
                Type::HIVE => { actor::Kind::SKITTER }
                _ => { actor::Kind::GLOB }
            });
            s.might.set(min(1.4, 0.22 + r.next() * 0.5 + hypot(x as f64, z as f64) / 12000.));
            return Dungeon::done(g, &s, x, z, &r);
        }
        Ref::NULL
    }
    /// Places under places: the way in lies on the floor of a cave, so only those who go down find it.
    pub fn cave(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        if g.N.hash(gx, gz, 740) > 0.86 { return Ref::NULL; }
        let r: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 741) * 4e9) as i64 as i32);
        let c: Ref<gen_::Col> = gen_::Col::new();
        'l2: for i in 0..18 {
            let x: i32 = ((gx as f64 + 0.13 + 0.74 * r.next()) * Dungeon::CAVES as f64) as i32;
            let z: i32 = ((gz as f64 + 0.13 + 0.74 * r.next()) * Dungeon::CAVES as f64) as i32;
            if x * x + z * z < 150 * 150 { continue; }
            g.column(x as f64 + 0.5, z as f64 + 0.5, &c);
            let lo: i32 = 38;
            let n: i32 = min(c.h.get() - 26., 330.) as i32 - lo;
            if n < 3 || c.h.get() < (Blocks::SEA + 4) as f64 || c.edge.get() < 10. { continue; }
            let from: i32 = r.set_next(n);
            let mut y: i32 = -1;
            {
                let mut k: i32 = 0;
                while k < n && y < 0 {
                    let q: i32 = lo + (from + k) % n;
                    if g.cave_d(&c, x as f64 + 0.5, q as f64 + 1.5, z as f64 + 0.5) < -0.8 && g.cave_d(&c, x as f64 + 0.5, q as f64 - 0.5, z as f64 + 0.5) > 0.
                        && g.cave_d(&c, x as f64 + 0.5, q as f64 + 0.5, z as f64 + 0.5) < 0. && g.cave_d(&c, x as f64 + 0.5, (q + 4) as f64, z as f64
                        + 0.5) < 0. { y = q; }
                    k += 1;
                }
            }
            if y < 0 { continue; }
            let mut open: i32 = 0;
            for k in 0..8 {
                if g.cave_d(&c, x as f64 + hpcore::exact::cos(k as f64 * 0.7854) * 6., (y + 2) as f64, z as f64
                    + hpcore::exact::sin(k as f64 * 0.7854) * 6.) < 0. { open += 1; }
            }
            if open < 3 { continue; }
            for q in g.chasms_near(x as f64, z as f64, 150.).iter() {
                if hypot(q[0] - x as f64, q[1] - z as f64) < 130. { continue 'l2; }
            }
            for o in g.doors_near(x as f64, z as f64, 175.).iter() {
                if !o.is_null() { continue 'l2; }
            }
            let bio: i32 = if c.mm.get() > 0.3 { 9 } else { c.bio.get() };
            let cold: bool = bio == 7 || bio == 8;
            let s: Ref<Site> = Site::new();
            let l: Arr<Type> = if bio == 9 { arr![Type::HIVE, Type::HIVE, Type::CRYSTAL, Type::MINE, Type::FORGE,
                Type::CRYPT] } else if cold { arr![Type::HIVE, Type::ICE, Type::CRYPT, Type::ICE] } else if bio == 6 || bio == Gen::MARSH
                || bio == Gen::ELDER { arr![Type::HIVE, Type::ROOTS, Type::CRYPT, Type::TEMPLE] } else if bio == 4 || bio == Gen::BADLANDS { arr![Type::HIVE,
                Type::HIVE, Type::FORGE, Type::TEMPLE] } else { arr![Type::HIVE, Type::HIVE, Type::MINE, Type::CRYSTAL, Type::CRYPT, Type::FORGE] };
            s.type_.set(l[r.set_next(l.len())]);
            s.seed.set((r.next() * 2e9) as i32);
            s.deep.set(true);
            s.foe.set(match s.type_.get() {
                Type::CRYPT | Type::TEMPLE | Type::ICE => { actor::Kind::BONELING }
                Type::MINE => { actor::Kind::GRUK }
                Type::HIVE => { actor::Kind::SKITTER }
                _ => { actor::Kind::GLOB }
            });
            s.might.set(min(1.4, 0.28 + r.next() * 0.45 + hypot(x as f64, z as f64) / 12000. + (c.h.get() - y as f64) / 900.));
            Dungeon::done(g, &s, x, z, &r);
            s.y.set(y - 1);
            s.key.xor(0x51ed27_i64 << 20);
            return s;
        }
        Ref::NULL
    }
    /// The side on which the cave around the way in is widest.
    pub fn widest(&self) -> i32 {
        self.g.column(self.site.x.get() as f64 + 0.5, self.site.z.get() as f64 + 0.5, &self.c);
        let mut b: i32 = 0;
        let mut best: f64 = 1e9;
        for q in 0..4 {
            let mut v: f64 = 0.;
            for k in (4..=14).step_by(3) {
                v += max(-4., min(4., self.g.cave_d(&self.c, self.site.x.get() as f64 + 0.5 + (Dungeon::st().DX[q] * k) as f64, self.top.get() as f64 + 1.5,
                    self.site.z.get() as f64 + 0.5 + (Dungeon::st().DZ[q] * k) as f64)));
            }
            if v < best {
                best = v;
                b = q;
            }
        }
        b
    }
    pub fn title_2(t: Type, w: &Arr<i32>) -> Str {
        let n: Str = Town::st().FIRST[w[0]].clone();
        let who: Str = Mob::st().NAMES[w[1]].clone();
        match t {
            Type::DEN => { cat!(n, " Den") }
            Type::CRYPT => { cat!("Crypt of ", who) }
            Type::FORT => { cat!("Fort ", n) }
            Type::MINE => { cat!(n, " Mine") }
            Type::TEMPLE => { cat!("Temple of the ", n) }
            Type::CRYSTAL => { cat!(n, " Hollow") }
            Type::ICE => { cat!("Vault of ", who) }
            Type::FORGE => { cat!("Forge of ", who) }
            Type::ROOTS => { cat!(n, " Roots") }
            Type::TOWER => { cat!(n, " Spire") }
            Type::HIVE => { cat!(n, " Hive") }
            Type::BUNKER => { cat!("Shelter ", w[2]) }
            Type::CATACOMB => { cat!("Ashen Crypt of ", who) }
            Type::ABBEY => { cat!(n, " Abbey") }
            Type::MINT => { cat!(n, " Mint") }
            Type::REFUGE => { cat!("Refuge ", w[2]) }
            Type::EMBER => { cat!("Emberworks ", w[2]) }
            Type::SIGNAL => { cat!("Signal Station ", w[2]) }
            _ => unreachable!(),
        }
    }
    /// The same place as Rust found it: Den.numbers in build/sites.rs.
    pub fn read(n: &Ref<core::Numbers>, deep: bool, town: &Ref<town::Site>) -> Ref<Site> {
        let s: Ref<Site> = Site::new();
        s.x.set(n.i());
        s.y.set(n.i());
        s.z.set(n.i());
        s.seed.set(n.i());
        s.type_.set(Type::values()[n.i()]);
        s.name.set(Dungeon::title_2(s.type_.get(), &n.set_i(3)));
        s.might.set(n.d());
        s.foe.set(actor::Kind::values()[n.i()]);
        s.town.set(town.clone());
        s.deep.set(deep);
        s.key.set(Chunk::key(s.x.get(), s.z.get()));
        if deep { s.key.xor(0x51ed27_i64 << 20); }
        s
    }
    pub fn done(g: &Ref<Gen>, s: &Ref<Site>, x: i32, z: i32, r: &Ref<noise::Rng>) -> Ref<Site> {
        g.column(x as f64, z as f64, &g.c_c);
        s.x.set(x);
        s.z.set(z);
        s.y.set((g.c_c.h.get() - 0.5).floor() as i32);
        s.key.set(Chunk::key(x, z));
        s.name.set(Dungeon::title_2(s.type_.get(), &arr![r.set_next(Town::st().FIRST.len()), r.set_next(Mob::st().NAMES.len()),
            if s.type_.get() == Type::BUNKER { 2 + r.set_next(97) } else { 0 }]));
        s.clone()
    }
    /// Level ground for the entrance, away from water, chasms, craters, pools and towns.
    pub fn fits(g: &Ref<Gen>, x: i32, z: i32) -> bool {
        let c: Ref<gen_::Col> = g.c_c.clone();
        g.column(x as f64, z as f64, &c);
        let h: f64 = c.h.get();
        if h < (Blocks::SEA + 6) as f64 || c.edge.get() < 17. || c.mm.get() > 0.75 || g.near_site(x as f64, z as f64, 30.) { return false; }
        for i in 0_i32..8 {
            let a: f64 = i as f64 * 0.7854;
            g.column(x as f64 + hpcore::exact::cos(a) * 8., z as f64 + hpcore::exact::sin(a) * 8., &c);
            if (c.h.get() - h).abs() > 2.6 || c.edge.get() < 8. { return false; }
        }
        let mut low: i32 = 0;
        for i in 0..16 {
            let a: f64 = i as f64 * 0.7854;
            let d: f64 = (if i < 8 { 30 } else { 52 }) as f64;
            g.column(x as f64 + hpcore::exact::cos(a) * d, z as f64 + hpcore::exact::sin(a) * d, &c);
            if c.h.get() < h - 9. { low += 1; }
        }
        if low > 5 { return false; }
        // there must be a hill to dig into
        for q in g.chasms_near(x as f64, z as f64, 150.).iter() {
            if hypot(q[0] - x as f64, q[1] - z as f64) < 130. { return false; }
        }
        // craters and the pools of floating islands keep away themselves
        true
    }
    pub fn ground(&self, x: f64, z: f64) -> f64 {
        self.g.column(x + 0.5, z + 0.5, &self.c);
        self.c.h.get()
    }
    pub fn at(&self, i: i32, j: i32) -> Ref<Room> {
        for q in self.rooms.look() {
            if q.i.get() == i && q.j.get() == j { return q.clone(); }
        }
        Ref::NULL
    }
    /// Rooms on a grid: one way to the keeper, and branches.
    pub fn walk(&self, face: i32) {
        let den: bool = self.type_.get() == Type::DEN;
        let want: i32 = if den { 3 } else { 5 + (self.site.might.get() * 2.4) as i32 + self.r.set_next(2) };
        let mut ox: i32 = self.site.x.get();
        let mut oz: i32 = self.site.z.get();
        let bi: i32 = Dungeon::st().DX[face];
        let bj: i32 = Dungeon::st().DZ[face];
        if self.type_.get().wild.get() {
            ox -= Dungeon::st().DX[face] * 21;
            oz -= Dungeon::st().DZ[face] * 21;
        }
        let way: List<Ref<Room>> = List::new();
        let y: Arr<i32> = Arr::<i32>::new(want);
        for tr in 0_i32..60 {
            way.clear();
            self.rooms.clear();
            let mut i: i32 = 0;
            let mut j: i32 = 0;
            let a: Ref<Room> = Room::new(0, 0, Use::ENTRY);
            way.add(a.clone());
            self.rooms.add(a.clone());
            while way.size() < want {
                let mut ok: bool = false;
                let mut q: i32 = self.r.set_next(4);
                {
                    let mut k: i32 = 0;
                    while k < 4 && !ok {
                        'c3: {
                            let p: i32 = i + Dungeon::st().DX[q];
                            let o: i32 = j + Dungeon::st().DZ[q];
                            if p.abs() > 3 || o.abs() > 3 || !self.at(p, o).is_null() || p == bi && o == bj { break 'c3; }
                            i = p;
                            j = o;
                            ok = true;
                        }
                        k += 1;
                        q = q + 1 & 3;
                    }
                }
                if !ok { break; }
                let n: Ref<Room> = Room::new(i, j, if way.size() == want - 1 { Use::BOSS } else if way.size() == want - 2
                    && !den { Use::GUARD } else { Use::HALL });
                way.add(n.clone());
                self.rooms.add(n.clone());
            }
            if way.size() < want { continue; }
            for q in way.look() { self.size(q, ox, oz); }
            for k in 0..y.len() {
                let q: Ref<Room> = way.get(k);
                let lim: i32 = self.limit(&q);
                let last: i32 = if k == 0 { self.top.get() - (if self.type_.get().wild.get() { 9 } else { 12 }) } else { y[k - 1] - (if den { self.r.set_next(2) } else { self.r.set_next(4) }) };
                y.set(k, max(16, min(lim, last)));
            }
            for k in (1..=y.len() - 1).rev() { y.set(k - 1, min(y[k - 1], y[k] + 4)); }
            if !self.type_.get().wild.get() || y[0] >= self.top.get() - 13 { break; }
            // otherwise the way down would be too steep
        }
        for k in 0..y.len() {
            way.at(k).y.set(y[k]);
            if k > 0 { self.join(way.at(k - 1), way.at(k), false); }
        }
        if !den {
            let l: Ref<Link> = self.links.get(self.links.size() - 1);
            l.barred.set(true);
        }
        // side rooms: the vault behind the keeper, the heart, a store, more halls
        let boss: Ref<Room> = way.get(way.size() - 1);
        if !den {
            let v: Ref<Room> = self.beside(&boss, Use::VAULT, ox, oz, bi, bj);
            if !v.is_null() { self.links.get(self.links.size() - 1).barred.set(true); }
        }
        let extra: Arr<Use> = arr![Use::HEART, Use::STORE, Use::HALL, Use::HALL];
        let n: i32 = if den { 1 } else { 2 + self.r.set_next(3) };
        for e in 0..n {
            for tr in 0..12 {
                if !self.beside(&way.get(if den { 1 } else { self.r.set_next(max(1, way.size() - 2)) }), extra[e], ox, oz, bi, bj).is_null() { break; }
            }
        }
        let mut has: bool = false;
        for q in self.rooms.look() { has |= q.use_.get() == Use::HEART; }
        if !has { way.at(1).use_.set(Use::HEART); }
        for a in self.rooms.look() {
            for q in (1_i32..4).step_by(2) {
                let b: Ref<Room> = self.at(a.i.get() + Dungeon::st().DX[q], a.j.get() + Dungeon::st().DZ[q]);
                if b.is_null() || a.use_.get().ordinal() >= 5 || b.use_.get().ordinal() >= 5 || (a.y.get() - b.y.get()).abs() > 3 || a.doors[q] != 0
                    || self.r.next() > 0.4 { continue; }
                self.join(a, &b, false);
            }
        }
    }
    pub fn size(&self, q: &Ref<Room>, ox: i32, oz: i32) {
        let d: Arr<i32> = match q.use_.get() {
            Use::ENTRY => { arr![4, 4, 6] }
            Use::HALL => { arr![3 + self.r.set_next(3), 3 + self.r.set_next(3), 5 + self.r.set_next(2)] }
            Use::GUARD => { arr![5, 5, 6] }
            Use::HEART => { arr![4, 4, 6] }
            Use::STORE => { arr![3, 3, 5] }
            Use::BOSS => { arr![6, 6, 9] }
            Use::VAULT => { arr![3, 3, 5] }
            _ => unreachable!(),
        };
        q.hx.set(d[0]);
        q.hz.set(d[1]);
        q.h.set(d[2]);
        if self.type_.get() == Type::DEN {
            q.hx.set(min(5, q.hx.get()));
            q.hz.set(min(5, q.hz.get()));
            q.h.set(min(6, q.h.get()));
        }
        q.x.set(ox + q.i.get() * Dungeon::PITCH);
        q.z.set(oz + q.j.get() * Dungeon::PITCH);
    }
    /// The highest floor that keeps the room well under the land above.
    pub fn limit(&self, q: &Ref<Room>) -> i32 {
        let mut m: f64 = 1e9;
        for b in -1..=1 {
            for a in -1..=1 {
                m = min(m, self.ground((q.x.get() + a * (q.hx.get() + 2)) as f64, (q.z.get() + b * (q.hz.get() + 2)) as f64));
            }
        }
        m as i32 - q.h.get() - 5
    }
    pub fn beside(&self, a: &Ref<Room>, u: Use, ox: i32, oz: i32, bi: i32, bj: i32) -> Ref<Room> {
        let mut q: i32 = self.r.set_next(4);
        {
            let mut k: i32 = 0;
            while k < 4 {
                'c4: {
                    let i: i32 = a.i.get() + Dungeon::st().DX[q];
                    let j: i32 = a.j.get() + Dungeon::st().DZ[q];
                    if i.abs() > 3 || j.abs() > 3 || !self.at(i, j).is_null() || i == bi && j == bj { break 'c4; }
                    let n: Ref<Room> = Room::new(i, j, u);
                    self.size(&n, ox, oz);
                    n.y.set(max(16, a.y.get() - (if u == Use::VAULT { 1 } else { self.r.set_next(3) })));
                    if n.y.get() > self.limit(&n) {
                        n.y.set(self.limit(&n));
                        if a.y.get() - n.y.get() > 4 || n.y.get() < 16 { break 'c4; }
                    }
                    self.rooms.add(n.clone());
                    self.join(a, &n, false);
                    return n;
                }
                k += 1;
                q = q + 1 & 3;
            }
        }
        Ref::NULL
    }
    pub fn join(&self, a: &Ref<Room>, b: &Ref<Room>, barred: bool) {
        let l: Ref<Link> = Link::new(a, b);
        l.barred.set(barred);
        self.links.add(l.clone());
        let q: i32 = Dungeon::side(a, b);
        a.doors.set(q, 1);
        b.doors.set(q ^ 1, 1);
    }
    pub fn side(a: &Ref<Room>, b: &Ref<Room>) -> i32 {
        if b.i.get() < a.i.get() { 0 } else if b.i.get() > a.i.get() { 1 } else if b.j.get() < a.j.get() { 2 } else { 3 }
    }
    // ------------------------------------------------------------ built places
    pub fn brick(&self) -> i32 {
        let q: f64 = self.r.next();
        if self.type_.get().wall.get() == Blocks::BR_MOSSY && q < 0.35 { Blocks::COBBLE } else if self.type_.get().wall.get() == Blocks::BR_STONE
            && q < 0.18 { Blocks::BR_MOSSY } else if self.type_.get().wall.get() == Blocks::BR_SAND && self.site.foe.get() == actor::Kind::BONELING
            && q < 0.10 { Blocks::RUNESTONE } else if self.type_.get().wall.get() == Blocks::BR_SLATE && self.type_.get() != Type::BUNKER
            && q < 0.06 { Blocks::M_COPPER } else { self.type_.get().wall.get() }
    }
    pub fn raise(&self, f: &Ref<gen_::Feature>, face: i32) {
        for l in self.links.look() { self.passage(l, false); }
        for q in self.rooms.look() {
            {
                let mut z: i32 = -q.hz.get() - 1;
                while z <= q.hz.get() + 1 {
                    {
                        let mut x: i32 = -q.hx.get() - 1;
                        while x <= q.hx.get() + 1 {
                            {
                                let mut y: i32 = -1;
                                while y <= q.h.get() {
                                    let e: bool = x.abs() > q.hx.get() || z.abs() > q.hz.get();
                                    let mut v: i32 = if y == -1 {
                                        if x + z & 3 == 0 && x - z & 3 == 0 && self.type_.get().trim.get() > 89 { self.type_.get().trim.get() } else { self.type_.get().floor.get() }
                                    } else if e || y == q.h.get() { self.brick() } else { Blocks::AIR };
                                    if e && y == q.h.get() - 1 && !(x.abs() > q.hx.get() && z.abs() > q.hz.get()) {
                                        v = if self.type_.get().trim.get() == Blocks::LOG_OAK { Blocks::COBBLE } else { self.type_.get().trim.get() };
                                    }
                                    self.vol.set(q.x.get() + x, q.y.get() + y, q.z.get() + z, v);
                                    y += 1;
                                }
                            }
                            x += 1;
                        }
                    }
                    z += 1;
                }
            }
        }
        for l in self.links.look() { self.passage(l, true); }
        self.well(self.rooms.at(0));
        if self.site.deep.get() { self.cavern(face); } else { self.entrance(f, face); }
    }
    /// A straight passage with steps in the middle; the doorways are cut when the rooms stand.
    pub fn passage(&self, l: &Ref<Link>, doors: bool) {
        let a: Ref<Room> = l.a.get();
        let b: Ref<Room> = l.b.get();
        let q: i32 = Dungeon::side(&a, &b);
        let dx: i32 = Dungeon::st().DX[q];
        let dz: i32 = Dungeon::st().DZ[q];
        let ha: i32 = if dx != 0 { a.hx.get() } else { a.hz.get() };
        let hb: i32 = if dx != 0 { b.hx.get() } else { b.hz.get() };
        let n: i32 = Dungeon::PITCH - ha - hb - 3;
        let drop: i32 = (a.y.get() - b.y.get()).abs();
        let from: i32 = 1 + (n - drop) / 2;
        let mut lv: i32 = a.y.get();
        let down: bool = b.y.get() < a.y.get();
        for k in 0_i32..=n + 1 {
            let x: i32 = a.x.get() + dx * (ha + 1 + k);
            let z: i32 = a.z.get() + dz * (ha + 1 + k);
            let was: i32 = lv;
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
            let gap: bool = k == 0 || k == n + 1;
            if gap != doors { continue; }
            let lo: i32 = min(was, lv);
            let hi: i32 = max(was, lv) + 4;
            for s in -2_i32..=2 {
                for y in lo - 1..=hi {
                    let e: bool = s.abs() == 2 || y == hi;
                    let X: i32 = x + dz * s;
                    let Z: i32 = z + dx * s;
                    if doors {
                        if !e && y >= lo { self.vol.set(X, y, Z, Blocks::AIR); }
                        continue;
                    }
                    self.vol.set(X, y, Z, if y == lo - 1 { self.type_.get().floor.get() } else if e { self.brick() } else if y == step { Blueprint::sh(self.type_.get().wall.get(), Blocks::S_STAIR + (if down { q ^ 1 } else { q })) } else { Blocks::AIR });
                }
            }
            if !doors && k == n / 2 + 1 && step < 0 {
                let s: i32 = if self.r.set_next(2) == 0 { 1 } else { -1 };
                self.vol.set(x + dz * s, lo + 2, z + dx * s, Props::at(Props::WALL_LAMP,
                    if dz != 0 { if s * dz > 0 { 0 } else { 1 } } else if s * dx > 0 { 2 } else { 3 }));
            }
            if !doors && !l.barred.get() && drop < n - 1 && k == 1 && self.r.next() < 0.30 && l.a.peek().use_.get() != Use::ENTRY
                && self.type_.get() != Type::FORT {
                for s in -1..=1 {
                    if s != (self.site.seed.get() >> 3) % 3 - 1 { self.vol.set(x + dz * s, lo, z + dx * s, Props::at(Props::SPIKES, 3)); }
                }
            }
            if doors && l.barred.get() && k == n + 1 {
                let o: Ref<Lock> = Lock::new();
                for s in -1..=1 {
                    for y in lo..hi { o.bars.add(arr![x + dz * s, y, z + dx * s, Props::at(Props::BARS, if dx != 0 { 1 } else { 3 })]); }
                }
                self.lock(l, &o);
            }
        }
    }
    pub fn lock(&self, l: &Ref<Link>, o: &Ref<Lock>) {
        for q in o.bars.look() { self.vol.set(q[0], q[1], q[2], q[3]); }
        o.need.set((if l.b.peek().use_.get() == Use::VAULT { 2 } else { 1 }) as i64);
        o.word.set(if l.b.peek().use_.get() == Use::VAULT { s!("The vault opens") } else { s!("The bars to the deepest hall rise") });
        self.locks.add(o.clone());
    }
    /// Winding stairs from the surface down into the first room, two steps wide around an open middle.
    pub fn well(&self, q: &Ref<Room>) {
        for y in q.y.get() + q.h.get()..self.top.get() {
            for z in -4_i32..=4 {
                for x in -4_i32..=4 {
                    let e: bool = x.abs() == 4 || z.abs() == 4;
                    self.vol.set(q.x.get() + x, y, q.z.get() + z, if e { if y == self.top.get() - 1 { self.type_.get().floor.get() } else { self.brick() } } else { Blocks::AIR });
                }
            }
        }
        let mut y: i32 = self.top.get();
        let turn: Arr<Arr<i32>> = arr![arr![1, 0], arr![0, 1], arr![-1, 0], arr![0, -1]];
        self.land(q, -3, -3, y - 1);
        {
            let mut s: i32 = 0;
            while y > q.y.get() {
                let dx: i32 = turn[s][0];
                let dz: i32 = turn[s][1];
                {
                    let mut k: i32 = -1;
                    while k <= 1 && y > q.y.get() {
                        y -= 1;
                        for w in 2..=3 {
                            let x: i32 = dx * k + dz * w;
                            let z: i32 = dz * k - dx * w;
                            self.vol.set(q.x.get() + x, y, q.z.get() + z, Blueprint::sh(self.type_.get().wall.get(), Blocks::S_STAIR
                                + (if dx > 0 { 1 } else if dx < 0 { 0 } else if dz > 0 { 3 } else { 2 })));
                            if y > q.y.get() { self.vol.set(q.x.get() + x, y - 1, q.z.get() + z, self.type_.get().wall.get()); }
                        }
                        k += 1;
                    }
                }
                if y > q.y.get() {
                    let cx: i32 = if dx + dz > 0 { if s == 0 { 2 } else { 2 } } else { -3 };
                    let cz: i32 = if s == 0 || s == 3 { -3 } else { 2 };
                    self.land(q, cx, cz, y - 1);
                    if y + 2 > q.y.get() + q.h.get() {
                        self.vol.set(q.x.get() + (if cx < 0 { -3 } else { 3 }), y + 2, q.z.get() + (if cz < 0 { -3 } else { 3 }), Props::at(Props::WALL_LAMP,
                            if cx < 0 { 1 } else { 0 }));
                    }
                }
                s = s + 1 & 3;
            }
        }
        {
            let mut k: i32 = self.top.get() - 1;
            while k > q.y.get() + 3 {
                self.vol.set(q.x.get(), k, q.z.get(), if k % 6 == 0 { Blocks::LANTERN } else { Props::at(Props::CHAIN, 3) });
                k -= 1;
            }
        }
    }
    pub fn land(&self, q: &Ref<Room>, x: i32, z: i32, y: i32) {
        for b in 0..2 {
            for a in 0..2 { self.vol.set(q.x.get() + x + a, y, q.z.get() + z + b, self.type_.get().floor.get()); }
        }
    }
    /// The building over the stairs. The origin is the ground in front of the door, the stairs lie at z -6.
    pub fn entrance(&self, f: &Ref<gen_::Feature>, face: i32) {
        let b: Ref<Blueprint> = Blueprint::new(&self.type_.get().label);
        let w: i32 = self.type_.get().wall.get();
        let t: i32 = self.type_.get().trim.get();
        let ruin: bool = self.type_.get() == Type::FORT || self.type_.get() == Type::TEMPLE;
        let tall: i32 = if self.type_.get() == Type::FORT { 7 } else if self.type_.get() == Type::FORGE { 6 } else if self.type_.get() == Type::BUNKER { 4 } else { 5 };
        b.fill(-5, -1, -11, 5, -1, -1, self.type_.get().floor.get());
        b.fill(-1, -1, 0, 1, -1, 1, self.type_.get().floor.get());
        for z in -11_i32..=-1 {
            for x in -5_i32..=5 {
                for y in 0_i32..tall {
                    let ex: bool = x.abs() == 5;
                    let ez: bool = z == -11 || z == -1;
                    let post: bool = ex && (z + 11) % 5 == 0 || ez && x.abs() % 5 == 0 && x != 0;
                    if !ex && !ez {
                        b.set(x, y, z, Blocks::AIR);
                        continue;
                    }
                    if z == -1 && x.abs() < 2 && y < 4 {
                        b.set(x, y, z, Blocks::AIR);
                        continue;
                    }
                    let broken: f64 = if ruin {
                        2.5 + 5. * self.g.N.n2(x as f64 * 0.35 + self.site.x.get() as f64, z as f64 * 0.35 + self.site.z.get() as f64).abs()
                            + (if post { 2 } else { 0 }) as f64
                    } else { 99. };
                    if y as f64 > broken { continue; }
                    if self.type_.get() == Type::TEMPLE && !post && y > 0 { continue; }
                    b.set(x, y, z, if post { if self.type_.get() == Type::TEMPLE { Blueprint::sh(Blocks::MARBLE,
                        Blocks::S_PILLAR) } else { t } } else if y == 2 && !ez && z & 1 == 0
                        && self.type_.get() != Type::FORT { Blocks::AIR } else { self.brick() });
                }
            }
        }
        if self.type_.get() == Type::BUNKER {
            for x in -6_i32..=6 {
                for z in -12_i32..=0 {
                    let e: bool = x.abs() == 6 || z == -12 || z == 0;
                    b.set(x, 4, z, if e { Blueprint::sh(w, Blocks::S_SLAB) } else { w });
                    if !e {
                        b.set(x, 5, z, if x.abs() == 5 || z == -11 || z == -1 { Blueprint::sh(w, Blocks::S_SLAB) } else { Blocks::GRASS | Blocks::PLACED });
                    }
                }
            }
        } else if !ruin {
            // a slab of masonry under turf
            Blueprint::gable(&b, -5, 5, -11, -1, tall, if self.type_.get() == Type::FORGE { Blocks::ROOF_RED } else { Blocks::ROOF_TEAL }, w);
            for x in -4..=4 {
                for z in -10..=-2 {
                    if b.get(x, tall, z) == 0 { b.set(x, tall, z, Blocks::AIR); }
                }
            }
        } else if self.type_.get() == Type::TEMPLE {
            for x in (-5..=5).step_by(10) {
                for z in -11..=-1 {
                    if self.r.next() < 0.72 { b.set(x, tall, z, Blocks::MARBLE); }
                }
            }
        }
        b.set(-2, 2, 0, Props::at(Props::WALL_LAMP, 3));
        b.set(2, 2, 0, Props::at(Props::WALL_LAMP, 3));
        b.set(-4, 0, -2, Props::at(if self.type_.get() == Type::FORT { Props::BARREL } else if self.type_.get() == Type::FORGE { Props::ANVIL } else { Props::BRAZIER }, 3));
        b.set(4, 0, -2, Props::at(if self.type_.get() == Type::FORT { Props::RACK } else { Props::BRAZIER }, 3));
        b.set(4, 0, -10, Props::at(if self.type_.get() == Type::CRYPT { Props::STATUE } else { Props::CRATE }, 3));
        if self.type_.get() == Type::FORGE {
            b.fill(-7, -1, -8, -6, 10, -7, Blocks::BR_SLATE);
            b.set(-7, 11, -8, Props::at(Props::BRAZIER, 0));
            b.set(-6, 11, -7, Props::at(Props::BRAZIER, 0));
        }
        let turns: i32 = if face == 3 { 0 } else if face == 0 { 1 } else if face == 2 { 2 } else { 3 };
        let ox: i32 = self.site.x.get() - Dungeon::spin(0, -6, turns)[0];
        let oz: i32 = self.site.z.get() - Dungeon::spin(0, -6, turns)[1];
        f.stamp(&self.g, &b.rotated(turns), ox, self.top.get(), oz);
        // what stands around it
        {
            let mut i: i32 = 0;
            while i < (if self.type_.get() == Type::CRYPT { 46 } else { 26 }) {
                'c5: {
                    let a: f64 = self.r.next() * 6.283;
                    let d: f64 = 10. + self.r.next() * 9.;
                    let x: i32 = self.site.x.get() + (hpcore::exact::cos(a) * d) as i32;
                    let z: i32 = self.site.z.get() + (hpcore::exact::sin(a) * d) as i32;
                    let y: i32 = self.g.ground_y(x as f64 + 0.5, z as f64 + 0.5) + 1;
                    if (y - self.top.get()).abs() > 2 || (x - self.door.peek()[0]).abs() + (z - self.door.peek()[2]).abs() < 5 { break 'c5; }
                    let s: i32 = self.r.set_next(4);
                    match self.type_.get() {
                        Type::CRYPT => {
                            f.add(x, y, z, Blueprint::sh(if self.r.set_next(3) == 0 { Blocks::BR_MOSSY } else { Blocks::COBBLE },
                                if s & 1 == 0 { Blocks::S_PANEL_X } else { Blocks::S_PANEL_Z }), 0);
                            if self.r.set_next(3) == 0 {
                                f.add(x + 1, y, z, if self.r.set_next(2) == 0 { Blocks::FL_WHITE } else { Props::at(Props::CANDLES, 3) }, 0);
                            }
                        }
                        Type::FORT => {
                            if i % 4 == 0 {
                                f.add(x, y, z, Props::at(Props::CRATE, s), 0);
                                f.add(x + 1, y, z, Props::at(Props::BARREL, s), 0);
                            } else if i % 4 == 1 {
                                {
                                    let mut k: i32 = 0;
                                    while k < 2 + self.r.set_next(4) {
                                        f.add(x, y + k, z, self.brick(), 0);
                                        k += 1;
                                    }
                                }
                            } else if i % 4 == 2 { f.add(x, y, z, Props::at(Props::HAY, s), 0); } else {
                                f.add(x, y, z, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE), 0);
                                f.add(x, y + 1, z, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE), 0);
                                f.add(x, y + 2, z, Props::at(Props::BONEPILE, s), 0);
                            }
                        }
                        Type::TEMPLE => {
                            let h: i32 = 1 + self.r.set_next(6);
                            if i < 11 {
                                for k in 0..h { f.add(x, y + k, z, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR), 0); }
                            } else if i == 12 { f.add(x, y, z, Props::at(Props::STATUE, s), 0); }
                        }
                        _ => {
                            if i % 3 == 0 { f.add(x, y, z, Props::at(if i % 2 == 0 { Props::GOODS } else { Props::CRATE }, s), 0); } else if i < 8 { f.add(x,
                                y, z, Blueprint::sh(Blocks::COBBLE, Blocks::S_SLAB), 0); }
                        }
                    }
                }
                i += 1;
            }
        }
    }
    /// Deep down there is no house over the stairs: a dome cut into the rock, a paved ring with pillars, and lights that somebody left burning.
    pub fn cavern(&self, face: i32) {
        let N: Ref<Noise> = self.g.N.clone();
        for z in -11..=11 {
            for x in -11..=11 {
                for y in 0..=10 {
                    let a: f64 = x as f64 / 9.2;
                    let b: f64 = (y as f64 - 0.5) / 8.2;
                    let k: f64 = z as f64 / 9.2;
                    let d: f64 = ((a * a + b * b + k * k).sqrt() - 1.) * 8. + 0.7 * N.n3((self.site.x.get() + x) as f64 * 0.2, y as f64 * 0.2,
                        (self.site.z.get() + z) as f64 * 0.2);
                    let i: i32 = self.vol.at(self.site.x.get() + x, self.top.get() + y, self.site.z.get() + z);
                    if d < 0.8 && i >= 0 && self.vol.v[i] as i32 == Dungeon::NONE {
                        if d < 0. { self.vol.rock(self.site.x.get() + x, self.top.get() + y, self.site.z.get() + z, Blocks::AIR, d); }
                    }
                }
            }
        }
        for z in -7_i32..=7 {
            for x in -7_i32..=7 {
                let m: i32 = max(x.abs(), z.abs());
                if m <= 4 || x * x + z * z > 62 { continue; }
                for y in 1..=3 {
                    self.vol.set(self.site.x.get() + x, self.top.get() - y, self.site.z.get() + z, if y == 1 {
                        if x + z & 3 == 0 && self.type_.get().trim.get() > 89 { self.type_.get().trim.get() } else { self.type_.get().floor.get() }
                    } else { self.brick() });
                }
            }
        }
        for a in (-1..=1).step_by(2) {
            for b in (-1..=1).step_by(2) {
                let x: i32 = self.site.x.get() + a * 5;
                let z: i32 = self.site.z.get() + b * 5;
                for y in 0..6 {
                    self.vol.set(x, self.top.get() + y, z, if y == 0 || y == 5 { self.type_.get().trim.get() } else {
                        Blueprint::sh(if self.type_.get().trim.get() == Blocks::LOG_OAK { Blocks::BR_STONE } else { self.type_.get().trim.get() },
                            Blocks::S_PILLAR)
                    });
                }
                self.vol.set(x - a, self.top.get() + 4, z, Props::at(Props::WALL_LAMP, if a > 0 { 0 } else { 1 }));
            }
        }
        let dx: i32 = Dungeon::st().DX[face];
        let dz: i32 = Dungeon::st().DZ[face];
        for s in (-1..=1).step_by(2) {
            self.vol.set(self.site.x.get() + dx * 6 + dz * s * 2, self.top.get(), self.site.z.get() + dz * 6 + dx * s * 2, Props::at(Props::STATUE, face));
            self.vol.set(self.site.x.get() + dx * 6 + dz * s * 3, self.top.get(), self.site.z.get() + dz * 6 + dx * s * 3, Props::at(Props::CANDLES, 3));
        }
        for s in -4_i32..=4 {
            if s.abs() > 1 {
                for q in 0..4 {
                    let w: i32 = 4;
                    if q == face { continue; }
                    self.vol.set(self.site.x.get() + (if Dungeon::st().DX[q] != 0 { Dungeon::st().DX[q] * w } else { s }), self.top.get(), self.site.z.get()
                        + (if Dungeon::st().DZ[q] != 0 { Dungeon::st().DZ[q] * w } else { s }), Blueprint::sh(self.type_.get().wall.get(), Blocks::S_SLAB));
                }
            }
        }
    }
    pub fn spin(mut x: i32, mut z: i32, turns: i32) -> Arr<i32> {
        for t in 0..turns {
            let n: i32 = -z;
            z = x;
            x = n;
        }
        arr![x, z]
    }
    /// One room over the other; the stairs climb along the walls. The keeper lives on top, close to the sky.
    pub fn tower(&self, f: &Ref<gen_::Feature>, face: i32) {
        let n: i32 = 5 + (self.site.might.get() * 3.) as i32 + self.r.set_next(2);
        let high: i32 = 6;
        let base: Ref<Blueprint> = Blueprint::new(&s!("tower"));
        for z in -8..=8 {
            for x in -8..=8 {
                if Dungeon::in_(x, z) || Dungeon::edge(x, z) { base.set(x, -1, z, self.type_.get().trim.get()); }
            }
        }
        f.stamp(&self.g, &base, self.site.x.get(), self.top.get(), self.site.z.get());
        for k in 0_i32..=n {
            let q: Ref<Room> = Room::new(0, k, if k == 0 { Use::ENTRY } else if k == n - 1 { Use::BOSS } else if k == n - 2 { Use::GUARD } else if k == 1 { Use::HEART } else if k == n { Use::VAULT } else if k == 2 { Use::STORE } else { Use::HALL });
            q.x.set(self.site.x.get());
            q.z.set(self.site.z.get());
            q.y.set(self.top.get() + k * high);
            q.hx.set(q.hz.put(6));
            q.h.set(high - 1);
            self.rooms.add(q.clone());
            let roof: bool = k == n;
            for z in -8_i32..=8 {
                for x in -8_i32..=8 {
                    let in_: bool = Dungeon::in_(x, z);
                    let ed: bool = !in_ && Dungeon::edge(x, z);
                    if !in_ && !ed {
                        if roof && max(x.abs(), z.abs()) <= 8 && x.abs() + z.abs() <= 13 {
                            self.vol.set(q.x.get() + x, q.y.get() - 1, q.z.get() + z, self.type_.get().trim.get());
                            if x + z & 1 == 0 { self.vol.set(q.x.get() + x, q.y.get(), q.z.get() + z, self.type_.get().wall.get()); }
                        }
                        continue;
                    }
                    {
                        let mut y: i32 = -1;
                        while y < (if roof { 2 } else { high - 1 }) {
                            let corner: bool = x.abs() + z.abs() >= 11;
                            let window: bool = !roof && y >= 1 && y <= 2 && (x == 0 || z == 0) && k > 0;
                            let v: i32 = if y == -1 {
                                if in_ { if k == 0 { Blocks::MARBLE } else { self.type_.get().floor.get() } } else { self.type_.get().trim.get() }
                            } else if in_ { Blocks::AIR } else if roof { if y == 0 || x
                                + z & 1 == 0 { self.type_.get().wall.get() } else { Blocks::AIR } } else if window { Blueprint::sh(Blocks::GLASS,
                                if x == 0 { Blocks::S_PANEL_X } else { Blocks::S_PANEL_Z }) } else if corner
                                && y < high - 2 { self.type_.get().trim.get() } else if y == high - 2 { self.type_.get().trim.get() } else { self.type_.get().wall.get() };
                            self.vol.set(q.x.get() + x, q.y.get() + y, q.z.get() + z, v);
                            y += 1;
                        }
                    }
                }
            }
        }
        for k in 0..n {
            let q: i32 = k & 3;
            let y: i32 = self.rooms.at(k).y.get();
            let mut o: Ref<Lock> = Ref::NULL;
            if k == n - 2 { o = Lock::new(); }
            // stairs along a wall, then a hole in the ceiling
            for j in 0..high {
                for w in 5..=6 {
                    let p: Arr<i32> = Dungeon::lane(q, j - 3, w);
                    for u in 0..j {
                        self.vol.set(self.site.x.get() + p[0], y + u, self.site.z.get() + p[1], self.type_.get().trim.get());
                    }
                    self.vol.set(self.site.x.get() + p[0], y + j, self.site.z.get() + p[1], Blueprint::sh(self.type_.get().trim.get(), Blocks::S_STAIR + p[2]));
                    if j >= 2 {
                        self.vol.set(self.site.x.get() + p[0], y + high - 1, self.site.z.get() + p[1],
                            if j == high - 1 { Blueprint::sh(self.type_.get().trim.get(), Blocks::S_STAIR + p[2]) } else { Blocks::AIR });
                    }
                    if !o.is_null() && j >= 2 && j < high - 1 {
                        o.bars.add(arr![self.site.x.get() + p[0], y + high - 1, self.site.z.get() + p[1], Props::at(Props::BARS, 3)]);
                    }
                }
            }
            if !o.is_null() {
                for e in o.bars.look() { self.vol.set(e[0], e[1], e[2], e[3]); }
                o.need.set(1);
                o.word.set(s!("The way to the top is open"));
                self.locks.add(o.clone());
            }
            let l: Arr<i32> = Dungeon::lane(q + 2, 2, 6);
            if k > 0 {
                self.vol.set(self.site.x.get() + l[0], y + 2, self.site.z.get() + l[1], Props::at(Props::WALL_LAMP, arr![3, 0, 2, 1][q + 2 & 3]));
            }
        }
        for s in -1..=1 {
            for y in 0..4 {
                self.vol.set(self.site.x.get() + (if Dungeon::st().DX[face] != 0 { Dungeon::st().DX[face] * 7 } else { s }), self.top.get() + y,
                    self.site.z.get() + (if Dungeon::st().DZ[face] != 0 { Dungeon::st().DZ[face] * 7 } else { s }),
                    if y == 3 { self.type_.get().trim.get() } else { Blocks::AIR });
            }
        }
        self.vol.set(self.site.x.get() - 2, self.top.get(), self.site.z.get() - 2, Props::at(Props::BRAZIER, 3));
        self.vol.set(self.site.x.get() + 2, self.top.get(), self.site.z.get() + 2, Props::at(Props::BRAZIER, 3));
        self.door.set(arr![self.site.x.get() + Dungeon::st().DX[face] * 9, self.top.get(), self.site.z.get() + Dungeon::st().DZ[face] * 9]);
    }
    /// Along wall q: a runs with the stairs, w away from the middle. The third number is the side the steps rise to, as a stair shape.
    pub fn lane(q: i32, a: i32, w: i32) -> Arr<i32> {
        match q & 3 { 0 => { arr![a, -w, 0] } 1 => { arr![w, a, 2] } 2 => { arr![-a, w, 1] } _ => { arr![-w, -a, 3] } }
    }
    pub fn in_(x: i32, z: i32) -> bool { x.abs() <= 6 && z.abs() <= 6 && x.abs() + z.abs() <= 10 }
    pub fn edge(x: i32, z: i32) -> bool {
        for b in -1..=1 {
            for a in -1..=1 {
                if Dungeon::in_(x + a, z + b) { return true; }
            }
        }
        false
    }
    // ------------------------------------------------------------ grown and dug places
    pub fn dig(&self, face: i32) {
        self.hollow.set(Arr::<f32>::new(self.vol.v.len()));
        self.hollow.get().fill(9.);
        let N: Ref<Noise> = self.g.N.clone();
        let bx: i32 = -Dungeon::st().DX[face];
        let bz: i32 = -Dungeon::st().DZ[face];
        let e: Ref<Room> = self.rooms.get(0);
        for q in self.rooms.look() {
            let hx: f64 = q.hx.get() as f64 + 1.4;
            let hz: f64 = q.hz.get() as f64 + 1.4;
            let hy: f64 = q.h.get() as f64 * 0.82;
            let cy: f64 = q.y.get() as f64 + q.h.get() as f64 * 0.22;
            self.carve(q.x.get() - q.hx.get() - 3, q.y.get() - 3, q.z.get() - q.hz.get() - 3, q.x.get() + q.hx.get() + 3, q.y.get() + q.h.get() + 3, q.z.get()
                + q.hz.get() + 3, &{
                let q = q.clone();
                let N = N.clone();
                fun!(move |x: f64, y: f64, z: f64| {
                    let a: f64 = (x - q.x.get() as f64 - 0.5) / hx;
                    let b: f64 = (y - cy) / hy;
                    let k: f64 = (z - q.z.get() as f64 - 0.5) / hz;
                    let l: f64 = (a * a + b * b + k * k).sqrt();
                    return max((l - 1.) * min(hy, hx) + 0.8 * N.n3(x * 0.23, y * 0.23, z * 0.23), q.y.get() as f64 - y);
                })
            });
        }
        for l in self.links.look() {
            let a: Ref<Room> = l.a.get();
            let b: Ref<Room> = l.b.get();
            self.tunnel(a.x.get() as f64 + 0.5, a.y.get() as f64, a.z.get() as f64 + 0.5, b.x.get() as f64 + 0.5, b.y.get() as f64, b.z.get() as f64 + 0.5,
                ((if Dungeon::side(&a, &b) < 2 { a.hx.get() } else { a.hz.get() }) - 1) as f64, ((if Dungeon::side(&a,
                &b) < 2 { b.hx.get() } else { b.hz.get() }) - 1) as f64);
        }
        self.tunnel(self.site.x.get() as f64 + 0.5 - (bx * 11) as f64, self.top.get() as f64, self.site.z.get() as f64 + 0.5 - (bz * 11) as f64,
            e.x.get() as f64 + 0.5, e.y.get() as f64, e.z.get() as f64 + 0.5, 6., 3.);
        let deep: bool = self.site.deep.get();
        let qx: f64 = self.site.x.get() as f64 + 0.5 - (bx * 8) as f64;
        let qz: f64 = self.site.z.get() as f64 + 0.5 - (bz * 8) as f64;
        let here: Ref<gen_::Col> = gen_::Col::new();
        if deep {
            self.carve(qx as i32 - 9, self.top.get() - 3, qz as i32 - 9, qx as i32 + 9, self.top.get() + 9, qz as i32 + 9, &{
                let N = N.clone();
                let this = me(self);
                fun!(move |x: f64, y: f64, z: f64| {
                    let a: f64 = (x - qx) / 6.4;
                    let b: f64 = (y - this.top.get() as f64 - 0.6) / 5.2;
                    let k: f64 = (z - qz) / 6.4;
                    return max(((a * a + b * b + k * k).sqrt() - 1.) * 5.4 + 0.9 * N.n3(x * 0.2, y * 0.2, z * 0.2), this.top.get() as f64 - y);
                })
            });
        }
        // a knoll over the way in
        let mx: f64 = self.site.x.get() as f64 + 0.5 + bx as f64 * 2.5;
        let mz: f64 = self.site.z.get() as f64 + 0.5 + bz as f64 * 2.5;
        let rock: i32 = if self.type_.get() == Type::ROOTS { Blocks::ANCIENTWOOD } else if self.type_.get() == Type::ICE { Blocks::ICE } else if self.type_.get() == Type::CRYSTAL { Blocks::SLATE } else { Blocks::STONE };
        {
            let mut z: i32 = self.vol.z0.get();
            while z < self.vol.z0.get() + self.vol.d.get() {
                {
                    let mut x: i32 = self.vol.x0.get();
                    while x < self.vol.x0.get() + self.vol.w.get() {
                        let gy: f64 = self.ground(x as f64, z as f64);
                        let dq: f64 = if deep { hypot(x as f64 + 0.5 - qx, z as f64 + 0.5 - qz) } else { 99. };
                        if dq < 13. { self.g.column(x as f64 + 0.5, z as f64 + 0.5, &here); }
                        let da: f64 = hypot(x as f64 + 0.5 - mx, z as f64 + 0.5 - mz);
                        let ang: f64 = (z as f64 + 0.5 - mz).atan2(x as f64 + 0.5 - mx);
                        let R: f64 = if self.type_.get() == Type::ROOTS { 5.4 + 1.5 * hpcore::exact::cos(ang * 6.) } else { 7.6 };
                        let near: bool = da < 13. && !deep;
                        {
                            let mut y: i32 = self.vol.y0.get();
                            while y < self.vol.y0.get() + self.vol.h.get() {
                                'c6: {
                                    let i: i32 = self.vol.at(x, y, z);
                                    let h: f64 = self.hollow.peek()[i] as f64;
                                    let land: f64 = gy - (y as f64 + 0.5);
                                    let mut knoll: f64 = -9.;
                                    if near {
                                        let u: f64 = y as f64 + 0.5 - self.top.get() as f64 + 2.;
                                        knoll = if self.type_.get() == Type::ROOTS { min(R + hpcore::exact::exp(-max(0., u - 1.) * 0.5) * 2.2 - u * 0.22 - da,
                                            9.4 - u) } else {
                                            (1. - (da * da / (R * R) + u * u / 60.).sqrt()) * 5. + 0.9 * N.n3(x as f64 * 0.21, y as f64 * 0.21, z as f64 * 0.21)
                                        };
                                    }
                                    let mut solid: f64 = max(land, knoll);
                                    if dq < 13. && h < 1.9 && h > 0. && y >= self.top.get() {
                                        let cd: f64 = self.g.cave_d(&here, x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5);
                                        if cd <= 0. {
                                            self.vol.rock(x, y, z, Blocks::AIR, max(-1., cd));
                                            break 'c6;
                                        }
                                        solid = min(solid, cd);
                                    }
                                    if h < 1.9 && (solid > -0.2 || h < 0.) {
                                        let mut d: f64 = min(solid, h);
                                        if h >= 1. && knoll <= land && land > 1. { d = 1.; }
                                        if d <= 0. && land < -1. && knoll < -1. { break 'c6; }
                                        self.vol.rock(x, y, z, if knoll > land { rock } else if h > 0.2 && (y + 1) as f64 <= self.floor_at(x, z,
                                            y) { self.type_.get().floor.get() } else { self.type_.get().wall.get() }, d);
                                    } else if knoll > -1. && knoll > land - 0.5 && y as f64 > gy - 3. { self.vol.rock(x, y, z, rock, solid); }
                                }
                                y += 1;
                            }
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
        for l in self.links.look() {
            if l.barred.get() { self.bars(l); }
        }
        if self.type_.get() == Type::MINE {
            for l in self.links.look() {
                if !l.barred.get() { self.frame(l); }
            }
        }
        self.mouth(bx, bz);
    }
    pub fn carve(&self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, f: &Fun<dyn Fn(f64, f64, f64) -> f64>) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                for y in y0..=y1 {
                    let i: i32 = self.vol.at(x, y, z);
                    if i >= 0 {
                        self.hollow.get().set(i, min(self.hollow.peek()[i] as f64, (f)(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5)) as f32);
                    }
                }
            }
        }
    }
    /// A round passage with a flat floor; it stays level for la and lb metres at its ends and slopes between them.
    pub fn tunnel(&self, ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64, la: f64, lb: f64) {
        let l: f64 = hypot(bx - ax, bz - az);
        let ux: f64 = (bx - ax) / l;
        let uz: f64 = (bz - az) / l;
        let N: Ref<Noise> = self.g.N.clone();
        self.carve(min(ax, bx) as i32 - 5, min(ay, by) as i32 - 4, min(az, bz) as i32 - 5, max(ax, bx) as i32 + 5, max(ay, by) as i32 + 7, max(az, bz) as i32
            + 5, &{
            let N = N.clone();
            fun!(move |x: f64, y: f64, z: f64| {
                let t: f64 = (x - ax) * ux + (z - az) * uz;
                let mut p: f64 = ((x - ax) * uz - (z - az) * ux).abs();
                let k: f64 = max(0., min(1., (t - la) / max(1., l - la - lb)));
                let fl: f64 = ay + (by - ay) * k;
                let over: f64 = max(0., max(-t, t - l));
                p = hypot(p, over);
                return max((hypot(p / 2., (y - fl - 1.35) / 2.25) - 1.) * 2. + 0.45 * N.n3(x * 0.3, y * 0.3, z * 0.3), fl - y);
            })
        });
    }
    /// Is this the rock right under a floor?
    pub fn floor_at(&self, x: i32, z: i32, y: i32) -> f64 {
        let i: i32 = self.vol.at(x, y + 1, z);
        let k: i32 = self.vol.at(x, y + 2, z);
        (if i >= 0 && self.hollow.peek()[i] < 0. || k >= 0 && self.hollow.peek()[k] < 0. { y + 1 } else { -1 }) as f64
    }
    pub fn bars(&self, l: &Ref<Link>) {
        let o: Ref<Lock> = Lock::new();
        let q: i32 = Dungeon::side(l.a.peek(), l.b.peek());
        let mx: i32 = (l.a.peek().x.get() + l.b.peek().x.get()) / 2;
        let mz: i32 = (l.a.peek().z.get() + l.b.peek().z.get()) / 2;
        for s in -4..=4 {
            {
                let mut y: i32 = min(l.a.peek().y.get(), l.b.peek().y.get()) - 1;
                while y <= max(l.a.peek().y.get(), l.b.peek().y.get()) + 6 {
                    let x: i32 = mx + Dungeon::st().DZ[q] * s;
                    let z: i32 = mz + Dungeon::st().DX[q] * s;
                    let i: i32 = self.vol.at(x, y, z);
                    if i >= 0 && (self.hollow.peek()[i] as f64) < 0.5 && self.vol.v[i] as i32 != Dungeon::NONE { o.bars.add(arr![x, y, z,
                        Props::at(Props::BARS, if Dungeon::st().DX[q] != 0 { 1 } else { 3 })]); }
                    y += 1;
                }
            }
        }
        self.lock(l, &o);
    }
    /// Pit props: two posts and a beam.
    pub fn frame(&self, l: &Ref<Link>) {
        let q: i32 = Dungeon::side(l.a.peek(), l.b.peek());
        let dx: i32 = Dungeon::st().DX[q];
        let dz: i32 = Dungeon::st().DZ[q];
        let ha: i32 = if dx != 0 { l.a.peek().hx.get() } else { l.a.peek().hz.get() };
        let hb: i32 = if dx != 0 { l.b.peek().hx.get() } else { l.b.peek().hz.get() };
        for k in (ha + 2..Dungeon::PITCH - hb - 1).step_by(3) {
            let x: i32 = l.a.peek().x.get() + dx * k;
            let z: i32 = l.a.peek().z.get() + dz * k;
            let fy: i32 = self.floor(x, z, max(l.a.peek().y.get(), l.b.peek().y.get()) + 2);
            if fy < 0 { continue; }
            for s in -2_i32..=2 {
                for y in 0_i32..=3 {
                    if s.abs() == 2 || y == 3 {
                        self.vol.set(x + dz * s, fy + y, z + dx * s, if y == 3 { Blocks::LOG_PINE } else { Blueprint::sh(Blocks::LOG_PINE, Blocks::S_PILLAR) });
                    }
                }
            }
            self.vol.set(x, fy + 2, z, if k % 2 == 0 { Blocks::LANTERN } else { Blocks::AIR });
        }
    }
    /// The first free cell over the floor, searching down from y; -1 when there is none.
    pub fn floor(&self, x: i32, z: i32, mut y: i32) -> i32 {
        {
            let mut k: i32 = 0;
            while k < 14 {
                if self.open(x, y, z) && !self.open(x, y - 1, z) { return y; }
                k += 1;
                y -= 1;
            }
        }
        -1
    }
    pub fn open(&self, x: i32, y: i32, z: i32) -> bool {
        let i: i32 = self.vol.at(x, y, z);
        i >= 0 && self.vol.v[i] as i32 == Blocks::AIR && (self.vol.r[i] as i32 == 0 || (self.vol.r[i] as i32) < -20)
    }
    /// Adds a spike or a root: a tapering rod of round material.
    pub fn grow(&self, x: f64, y: f64, z: f64, mut dx: f64, mut dy: f64, mut dz: f64, len: f64, r0: f64, r1: f64, id: i32) {
        let l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        dx /= l;
        dy /= l;
        dz /= l;
        let e: f64 = max(r0, r1) + 1.2;
        let ex: f64 = x + dx * len;
        let ey: f64 = y + dy * len;
        let ez: f64 = z + dz * len;
        {
            let mut k: i32 = (min(z, ez) - e) as i32;
            while k as f64 <= max(z, ez) + e {
                {
                    let mut i: i32 = (min(x, ex) - e) as i32;
                    while i as f64 <= max(x, ex) + e {
                        {
                            let mut j: i32 = (min(y, ey) - e) as i32;
                            while j as f64 <= max(y, ey) + e {
                                'c7: {
                                    let px: f64 = i as f64 + 0.5 - x;
                                    let py: f64 = j as f64 + 0.5 - y;
                                    let pz: f64 = k as f64 + 0.5 - z;
                                    let t: f64 = max(0., min(len, px * dx + py * dy + pz * dz));
                                    let d: f64 = r0 + (r1 - r0) * t / len - (Dungeon::sq(px - dx * t) + Dungeon::sq(py - dy * t)
                                        + Dungeon::sq(pz - dz * t)).sqrt();
                                    if d <= -0.9 { break 'c7; }
                                    let q: i32 = self.vol.at(i, j, k);
                                    if q < 0 { break 'c7; }
                                    let none: bool = self.vol.v[q] as i32 == Dungeon::NONE;
                                    if if none {
                                        d <= 0. || (j as f64) < (if self.site.deep.get() { self.top.get() as f64 } else { self.ground(i as f64,
                                            k as f64) }) - 1.
                                    } else {
                                        self.vol.r[q] as i32 == 0 || d * 127. <= self.vol.r[q] as f64 || self.vol.v[q] as i32 != Blocks::AIR
                                            && !Blocks::smooth(self.vol.v[q] as i32)
                                    } { break 'c7; }
                                    self.vol.rock(i, j, k, if d > 0. { id } else { Blocks::AIR }, d);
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
    pub fn sq(v: f64) -> f64 { v * v }
    /// A cluster of eggs on the floor.
    pub fn eggs(&self, x: f64, y: f64, z: f64, n: i32) {
        for k in 0..n {
            let a: f64 = self.r.next() * 6.283;
            let d: f64 = k as f64 * 0.5;
            let fx: i32 = (x + hpcore::exact::cos(a) * d).floor() as i32;
            let fz: i32 = (z + hpcore::exact::sin(a) * d).floor() as i32;
            let fy: i32 = self.floor(fx, fz, y as i32 + 2);
            if fy < 0 { continue; }
            self.grow(fx as f64 + 0.5, fy as f64 + 0.1, fz as f64 + 0.5, 0., 1., 0., 0.5 + self.r.next() * 0.3, 0.62, 0.46, Blocks::STEMFLESH);
        }
    }
    /// Signs of what waits inside.
    pub fn mouth(&self, bx: i32, bz: i32) {
        let fx: i32 = self.site.x.get() - bx * 6;
        let fz: i32 = self.site.z.get() - bz * 6;
        match self.type_.get() {
            Type::MINE => {
                for k in 0_i32..2 {
                    for s in -3_i32..=3 {
                        for y in 0_i32..=4 {
                            if s.abs() == 3 || y == 4 {
                                self.vol.set(fx + bx * k * 3 + bz * s, self.top.get() + y, fz + bz * k * 3 + bx * s,
                                    if y == 4 { Blocks::LOG_PINE } else { Blueprint::sh(Blocks::LOG_PINE, Blocks::S_PILLAR) });
                            }
                        }
                    }
                }
                self.vol.set(fx, self.top.get() + 3, fz, Blocks::LANTERN);
                self.vol.set(fx - bx * 2 + bz * 5, self.top.get(), fz - bz * 2 + bx * 5, Props::at(Props::LOGPILE, 3));
                self.vol.set(fx - bx * 2 - bz * 5, self.top.get(), fz - bz * 2 - bx * 5, Props::at(Props::BARREL, 3));
            }
            Type::CRYSTAL => {
                for k in 0..7 {
                    let a: f64 = k as f64 * 0.9 + self.r.next() * 0.5;
                    let d: f64 = 5.5 + self.r.next() * 2.5;
                    let x: f64 = self.site.x.get() as f64 + bx as f64 * 2.5 + hpcore::exact::cos(a) * d;
                    let z: f64 = self.site.z.get() as f64 + bz as f64 * 2.5 + hpcore::exact::sin(a) * d;
                    if (x - self.site.x.get() as f64) * -bx as f64 + (z - self.site.z.get() as f64) * -bz as f64 > 3. { continue; }
                    self.grow(x, (self.top.get() - 1) as f64, z, hpcore::exact::cos(a) * 0.35, 1., hpcore::exact::sin(a) * 0.35, 3. + self.r.next() * 5., 0.9,
                        0.15, if self.r.set_next(3) == 0 { Blocks::CRYSTAL_PINK } else { Blocks::CRYSTAL_CYAN });
                }
            }
            Type::ICE => {
                for k in 0..8 {
                    let a: f64 = k as f64 * 0.8;
                    let d: f64 = 6.6;
                    let x: f64 = self.site.x.get() as f64 + bx as f64 * 2.5 + hpcore::exact::cos(a) * d;
                    let z: f64 = self.site.z.get() as f64 + bz as f64 * 2.5 + hpcore::exact::sin(a) * d;
                    if (x - self.site.x.get() as f64) * -bx as f64 + (z - self.site.z.get() as f64) * -bz as f64 > 3. { continue; }
                    self.grow(x, (self.top.get() - 1) as f64, z, hpcore::exact::cos(a) * 0.15, 1., hpcore::exact::sin(a) * 0.15, 4. + self.r.next() * 5., 1.,
                        0.1, Blocks::ICE);
                }
            }
            Type::HIVE => {
                // a lip of wax around the way in, with drips and the first eggs
                for k in 0..11 {
                    let a: f64 = k as f64 * 0.571;
                    let d: f64 = 4.6 + self.r.next() * 1.2;
                    let x: f64 = self.site.x.get() as f64 + 0.5 + bx as f64 * 1.5 + hpcore::exact::cos(a) * d;
                    let z: f64 = self.site.z.get() as f64 + 0.5 + bz as f64 * 1.5 + hpcore::exact::sin(a) * d;
                    if (x - self.site.x.get() as f64) * -bx as f64 + (z - self.site.z.get() as f64) * -bz as f64 > 3.4 { continue; }
                    self.grow(x, (self.top.get() - 1) as f64, z, -hpcore::exact::cos(a) * 0.22, 1., -hpcore::exact::sin(a) * 0.22, 3.4 + self.r.next() * 4.,
                        1.15, 0.35, Blocks::COMB);
                }
                for k in 0..6 {
                    let a: f64 = self.r.next() * 6.283;
                    let d: f64 = 5. + self.r.next() * 3.;
                    self.eggs(fx as f64 + hpcore::exact::cos(a) * d, self.top.get() as f64, fz as f64 + hpcore::exact::sin(a) * d, 2);
                }
            }
            Type::ROOTS => {
                for k in 0..7 {
                    let a: f64 = k as f64 * 0.9 + 0.3;
                    let x: f64 = self.site.x.get() as f64 + bx as f64 * 2.5 + hpcore::exact::cos(a) * 5.;
                    let z: f64 = self.site.z.get() as f64 + bz as f64 * 2.5 + hpcore::exact::sin(a) * 5.;
                    if (x - self.site.x.get() as f64) * -bx as f64 + (z - self.site.z.get() as f64) * -bz as f64 > 3. { continue; }
                    self.grow(x, self.top.get() as f64 + 2.4, z, hpcore::exact::cos(a), -0.42, hpcore::exact::sin(a), 7., 1.1, 0.3, Blocks::ANCIENTWOOD);
                }
                self.vol.set(fx + bz * 3, self.top.get(), fz + bx * 3, Blocks::GLOWCAP);
                self.vol.set(fx - bz * 3, self.top.get(), fz - bx * 3, Blocks::GLOWCAP);
            }
            _ => {
                for k in 0..5 {
                    let x: i32 = fx - bx * self.r.set_next(4) + bz * (self.r.set_next(9) - 4);
                    let z: i32 = fz - bz * self.r.set_next(4) + bx * (self.r.set_next(9) - 4);
                    let y: i32 = if self.site.deep.get() { self.floor(x, z, self.top.get() + 2) } else { self.g.ground_y(x as f64 + 0.5, z as f64 + 0.5) + 1 };
                    if y > 0 && self.vol.at(x, y, z) >= 0 { self.vol.set(x, y, z, Props::at(Props::BONEPILE, self.r.set_next(4))); }
                }
            }
        }
    }
    // ------------------------------------------------------------ what is in the rooms
    /// A free place for a thing on the floor along a wall, away from the doors, or null.
    pub fn wallside(&self, q: &Ref<Room>) -> Arr<i32> {
        for tr in 0_i32..30 {
            let s: i32 = self.r.set_next(4);
            let len: i32 = if s < 2 { q.hz.get() } else { q.hx.get() };
            let o: i32 = self.r.set_next(len * 2 + 1) - len;
            if o.abs() < 2 { continue; }
            let in_: i32 = if self.type_.get().wild.get() { self.r.set_next(2) } else { 0 };
            let x: i32 = q.x.get() + (if s == 0 { -q.hx.get() + in_ } else if s == 1 { q.hx.get() - in_ } else { o });
            let z: i32 = q.z.get() + (if s == 2 { -q.hz.get() + in_ } else if s == 3 { q.hz.get() - in_ } else { o });
            let y: i32 = if self.type_.get().wild.get() { self.floor(x, z, q.y.get() + 2) } else { q.y.get() };
            if y < 0 || (y - q.y.get()).abs() > 1 || !self.open(x, y, z) || self.open(x, y - 1, z) { continue; }
            if self.type_.get() == Type::TOWER && (!Dungeon::in_(x - self.site.x.get(), z - self.site.z.get()) || !self.open(x, y + 1, z) || self.vol.get(x,
                y - 1, z) == Props::at(Props::BARS, 3)) { continue; }
            return arr![x, y, z, s ^ 1];
        }
        Arr::NULL
    }
    pub fn put(&self, q: &Ref<Room>, id: i32, n: i32) {
        for i in 0..n {
            let p: Arr<i32> = self.wallside(q);
            if p.is_null() { continue; }
            let a: i32 = self.old(id, &p);
            if a != id {
                self.vol.set(p[0], p[1], p[2], Props::at(a, p[3]));
                self.r.set_next(16);
            } else {
                self.vol.set(p[0], p[1], p[2], if Props::is(id) { Props::at_3(id, p[3], self.r.set_next(16)) } else { id });
            }
        }
    }
    /// The dark furniture of old places instead of the everyday kind, where it belongs.
    pub fn old(&self, id: i32, p: &Arr<i32>) -> i32 {
        let h: f64 = self.shade(p);
        let k: f64 = h * 7. % 1.;
        if h > 0.55 { return id; }
        let n: Str = match self.type_.get() {
            Type::CRYPT | Type::TEMPLE | Type::ICE => {
                match id {
                    Props::VASES | Props::BONEPILE => { if k < 0.5 { s!("Ossuary Urn") } else if k < 0.7 { s!("Vigil Kneeler") } else { Str::NULL } }
                    Props::STATUE => { s!("Saint Reliquary") }
                    Props::LECTERN => { s!("Vigil Kneeler") }
                    Props::CANDLES => { if k < 0.3 { s!("Saint Reliquary") } else { Str::NULL } }
                    _ => { Str::NULL }
                }
            }
            Type::TOWER => {
                match id {
                    Props::BOTTLES => { if k < 0.5 { s!("Stillroom Bench") } else { s!("Apothecary Drawers") } }
                    Props::MAPTABLE | Props::LECTERN => { s!("Raven Bureau") }
                    Props::CHAIR => { s!("Mourning Settee") }
                    Props::CRATE => { s!("Vesper Wardrobe") }
                    Props::VASES => { if k < 0.5 { s!("Crypt Mirror") } else { s!("Ossuary Urn") } }
                    _ => { Str::NULL }
                }
            }
            Type::FORT => {
                match id {
                    Props::CAULDRON => { s!("Iron Cookstove") }
                    Props::RACK => { s!("Fletchers Rack") }
                    Props::HAY => { s!("Pilgrim Cot") }
                    Props::BARREL => { s!("Tavern Tap") }
                    Props::DUMMY => { s!("Tanners Frame") }
                    Props::CRATE => { if k < 0.4 { s!("Tithe Coffer") } else { Str::NULL } }
                    _ => { Str::NULL }
                }
            }
            Type::MINE => {
                if id == Props::BARREL { s!("Tavern Tap") } else if id == Props::SACKS { s!("Pilgrim Cot") } else { Str::NULL }
            }
            _ => { Str::NULL }
        };
        if n.is_null() { id } else { Home::id(&n) }
    }
    pub fn shade(&self, p: &Arr<i32>) -> f64 {
        let mut h: i64 = (p[0] + self.site.x.get()) as i64 * 73428767 ^ (p[2] + self.site.z.get()) as i64 * 912931 ^ p[1] as i64 * 19349663;
        h = (h ^ (h as u64 >> 13) as i64) * 1274126177;
        ((h ^ (h as u64 >> 16) as i64) & 0xffff as i64) as f64 / 65536.
    }
    pub fn free(&self, x: i32, y: i32, z: i32, v: i32) {
        if self.open(x, y, z) && !self.open(x, y - 1, z) { self.vol.set(x, y, z, v); }
    }
    pub fn chest(&self, q: &Ref<Room>, dx: i32, dz: i32) -> Arr<i32> {
        for o in arr![arr![dx, dz], arr![0, 0], arr![1, 1], arr![-1, 1], arr![1, -1], arr![-1, -1], arr![2, 0], arr![0, 2]].iter() {
            let x: i32 = q.x.get() + o[0];
            let z: i32 = q.z.get() + o[1];
            let y: i32 = if self.type_.get().wild.get() { self.floor(x, z, q.y.get() + 2) } else { q.y.get() };
            if y >= 0 && self.open(x, y, z) && !self.open(x, y - 1, z) {
                self.vol.set(x, y, z, Blocks::CHEST);
                return arr![x, y, z];
            }
        }
        Arr::NULL
    }
    pub fn furnish(&self, q: &Ref<Room>) {
        let k: i32 = self.r.set_next(3);
        let big: i32 = min(q.hx.get(), q.hz.get());
        let wild: bool = self.type_.get().wild.get();
        if !wild && big >= 5 && self.type_.get() != Type::TOWER {
            for b in (-1..=1).step_by(2) {
                for a in (-1..=1).step_by(2) {
                    let x: i32 = q.x.get() + a * (q.hx.get() - 2);
                    let z: i32 = q.z.get() + b * (q.hz.get() - 2);
                    {
                        let mut y: i32 = 0;
                        while y < q.h.get() {
                            self.vol.set(x, q.y.get() + y, z, if y == 0 || y == q.h.get() - 1 { self.type_.get().trim.get() } else {
                                Blueprint::sh(if self.type_.get().trim.get() == Blocks::LOG_OAK { Blocks::BR_STONE } else { self.type_.get().trim.get() },
                                    Blocks::S_PILLAR)
                            });
                            y += 1;
                        }
                    }
                }
            }
        }
        if !wild && self.type_.get() != Type::TOWER && q.use_.get() != Use::ENTRY {
            for s in 0..4 {
                if q.doors[s] == 0 || q.use_.get() == Use::BOSS {
                    let o: i32 = if q.use_.get() == Use::BOSS { 3 } else { 0 };
                    let x: i32 = q.x.get() + (if s < 2 { Dungeon::st().DX[s] * q.hx.get() } else { o });
                    let z: i32 = q.z.get() + (if s < 2 { o } else { Dungeon::st().DZ[s] * q.hz.get() });
                    self.vol.set(x, q.y.get() + 2, z, Props::at(Props::WALL_LAMP, s ^ 1));
                    if q.use_.get() != Use::BOSS && self.r.next() < 0.5 { break; }
                }
            }
        }
        if wild {
            {
                let mut i: i32 = 0;
                while i < (if q.use_.get() == Use::BOSS { 8 } else { 4 }) + (if self.type_.get() == Type::CRYSTAL { 4 } else { 0 }) {
                    self.grown(q, i);
                    i += 1;
                }
            }
        }
        match q.use_.get() {
            Use::HEART => {
                self.heart(q);
                return;
            }
            Use::VAULT => {
                self.vault.set(self.chest(q, 0, 0));
                self.put(q, if self.type_.get() == Type::FORT { Props::CRATE } else { Props::VASES }, 2);
                self.put(q, Blocks::M_GOLD, 1 + (self.site.might.get() * 2.) as i32);
                return;
            }
            Use::STORE => {
                self.chest(q, 0, 0);
                self.put(q, Props::CRATE, 2);
                self.put(q, Props::BARREL, 2);
                self.put(q, Props::WEB, 1);
                return;
            }
            Use::ENTRY => {
                self.put(q, if self.type_.get() == Type::CRYPT { Props::BONEPILE } else { Props::VASES }, if wild { 0 } else { 2 });
                if self.type_.get() == Type::TEMPLE {
                    for z in -1..=1 {
                        for x in -1..=1 {
                            self.vol.set(q.x.get() + x, q.y.get() - 1, q.z.get() + z, Blocks::WATER);
                            self.vol.set(q.x.get() + x, q.y.get() - 2, q.z.get() + z, self.type_.get().floor.get());
                        }
                    }
                }
                return;
            }
            _ => {}
        }
        if q.use_.get() == Use::BOSS {
            if self.type_.get() != Type::TOWER && self.type_.get() != Type::DEN && !wild {
                self.free(q.x.get(), q.y.get(), q.z.get(), Props::at(if self.type_.get() == Type::FORGE { Props::ANVIL } else { Props::THRONE }, 3));
            }
            if self.type_.get() == Type::TOWER { self.free(q.x.get() + 2, q.y.get(), q.z.get() + 2, Props::at(Props::TELESCOPE, 0)); }
            if self.type_.get() == Type::CRYPT || self.type_.get() == Type::TEMPLE { self.free(q.x.get() - 3, q.y.get(), q.z.get(),
                Props::at(Home::id(&s!("Bone Altar")), 3)); }
            self.put(q, Props::BRAZIER, if wild && self.type_.get() != Type::MINE { 0 } else { 2 });
            if self.type_.get() == Type::ROOTS || self.type_.get() == Type::DEN { self.put(q, Blocks::GLOWCAP, 6); }
            self.put(q, Props::BONEPILE, 2);
            if self.vaultless() { self.vault.set(self.chest(q, 0, 3)); }
            return;
        }
        match self.type_.get() {
            Type::CRYPT => {
                if k == 0 {
                    for s in (-1..=1).step_by(2) {
                        {
                            let mut o: i32 = -q.hz.get() + 1;
                            while o < q.hz.get() {
                                self.free(q.x.get() + s * (q.hx.get() - 1), q.y.get(), q.z.get() + o, Props::at(Props::COFFIN, 3));
                                o += 3;
                            }
                        }
                    }
                } else if k == 1 {
                    self.put(q, Props::BONEPILE, 4);
                    self.put(q, Props::WEB, 2);
                } else {
                    self.free(q.x.get(), q.y.get(), q.z.get(), Props::at(Props::STATUE, self.r.set_next(4)));
                    self.put(q, Props::CANDLES, 3);
                }
            }
            Type::FORT => {
                if k == 0 {
                    self.put(q, Props::RACK, 2);
                    self.put(q, Props::DUMMY, 1);
                    self.put(q, Props::CRATE, 2);
                } else if k == 1 {
                    self.free(q.x.get(), q.y.get(), q.z.get(), Props::at(Props::TABLE, 0));
                    self.put(q, Props::CHAIR, 2);
                    self.put(q, Props::CAULDRON, 1);
                    self.put(q, Props::SACKS, 2);
                } else { self.put(q, Props::HAY, 5); }
                self.put(q, Props::BARREL, 1);
            }
            Type::HIVE => {
                self.ore(q, 9);
                self.put(q, if k == 0 { Props::WEB } else if k == 1 { Props::BONEPILE } else { Blocks::GLOWCAP }, 2);
            }
            Type::MINE => {
                self.put(q, Props::LOGPILE, 1);
                self.put(q, Props::CRATE, 2);
                self.put(q, if k == 0 { Props::BARREL } else if k == 1 { Props::GRINDSTONE } else { Props::SACKS }, 2);
                self.ore(q, 26);
            }
            Type::TEMPLE => {
                if k == 0 && big > 2 {
                    for z in -big + 2..=big - 2 {
                        for x in -big + 2..=big - 2 {
                            if x.abs() == big - 2 && z.abs() == big - 2 && big > 3 { continue; }
                            self.vol.set(q.x.get() + x, q.y.get() - 1, q.z.get() + z, Blocks::WATER);
                            self.vol.set(q.x.get() + x, q.y.get() - 2, q.z.get() + z, self.type_.get().floor.get());
                        }
                    }
                } else if k == 1 {
                    self.put(q, Blocks::SHELF, 4);
                    self.put(q, Props::LECTERN, 1);
                } else {
                    self.free(q.x.get(), q.y.get(), q.z.get(), Props::at(Props::STATUE, self.r.set_next(4)));
                    self.put(q, Props::VASES, 3);
                }
            }
            Type::FORGE => {
                if k == 0 {
                    for s in (-1_i32..=1).step_by(2) {
                        {
                            let mut o: i32 = -q.hz.get() + 1;
                            while o < q.hz.get() {
                                'c8: {
                                    if o.abs() < 2 { break 'c8; }
                                    self.vol.set(q.x.get() + s * (q.hx.get() - 1), q.y.get() - 1, q.z.get() + o, Blocks::LAVA);
                                    self.vol.set(q.x.get() + s * (q.hx.get() - 1), q.y.get() - 2, q.z.get() + o, self.type_.get().wall.get());
                                }
                                o += 1;
                            }
                        }
                    }
                } else if k == 1 {
                    self.put(q, Blocks::FURNACE, 2);
                    self.put(q, Props::ANVIL, 1);
                    self.put(q, Props::LOGPILE, 1);
                } else {
                    self.put(q, Props::RACK, 2);
                    self.put(q, Props::GOODS, 1);
                    self.put(q, Props::GRINDSTONE, 1);
                }
            }
            Type::TOWER => {
                if k == 0 {
                    self.put(q, Blocks::SHELF, 4);
                    self.put(q, Props::LECTERN, 1);
                } else if k == 1 {
                    self.put(q, Props::MAPTABLE, 1);
                    self.put(q, Props::CHAIR, 1);
                    self.put(q, Props::VASES, 2);
                } else {
                    self.put(q, Props::BOTTLES, 2);
                    self.put(q, Props::CAULDRON, 1);
                    self.put(q, Props::CRATE, 1);
                }
                self.put(q, Props::CANDLES, 1);
            }
            Type::BUNKER => {
                if k == 0 {
                    for s in (-1_i32..=1).step_by(2) {
                        {
                            let mut o: i32 = -q.hz.get() + 1;
                            while o < q.hz.get() {
                                if o.abs() > 1 { self.free(q.x.get() + s * (q.hx.get() - 1), q.y.get(), q.z.get() + o, Props::at(Props::HAY, 3)); }
                                o += 2;
                            }
                        }
                    }
                    self.put(q, Props::CRATE, 1);
                } else if k == 1 {
                    self.put(q, Blocks::BENCH, 1);
                    self.put(q, Blocks::FURNACE, 1);
                    self.put(q, Props::RACK, 1);
                    self.put(q, Props::ANVIL, 1);
                    self.put(q, Props::BARREL, 1);
                } else {
                    self.free(q.x.get(), q.y.get(), q.z.get(), Props::at(Props::TABLE, 0));
                    self.put(q, Props::CHAIR, 2);
                    self.put(q, Blocks::SHELF, 3);
                    self.put(q, Props::MAPTABLE, 1);
                    self.put(q, Props::SACKS, 2);
                }
            }
            Type::ICE => {
                self.put(q, Props::STATUE, k);
                self.put(q, Props::COFFIN, if k == 0 { 2 } else { 0 });
            }
            Type::ROOTS => {
                self.put(q, Props::WEB, 2);
                self.put(q, Blocks::GLOWCAP, 5);
                self.put(q, Blocks::MOONBLOOM, 1);
            }
            Type::CRYSTAL => { self.ore(q, 16); }
            _ => {
                self.put(q, Props::BONEPILE, 3);
                self.put(q, Props::HAY, 2);
            }
        }
        if self.r.next() < 0.30 + self.site.might.get() * 0.2 && self.type_.get() != Type::DEN {
            let p: Arr<i32> = self.wallside(q);
            if !p.is_null() { self.vol.set(p[0], p[1], p[2], Blocks::CHEST); }
        }
    }
    /// What time leaves in a built room: webs in the corners, faded banners, chains, fallen stones.
    pub fn age(&self, q: &Ref<Room>) {
        let tower: bool = self.type_.get() == Type::TOWER;
        let dye: i32 = self.r.set_next(16);
        let up: i32 = q.y.get() + q.h.get() - 1 - (if tower { 1 } else { 0 });
        for b in (-1..=1).step_by(2) {
            for a in (-1..=1).step_by(2) {
                if !tower && self.r.next() < 0.45 {
                    self.air(q.x.get() + a * q.hx.get(), up, q.z.get() + b * q.hz.get(), Props::at(Props::WEB, if a < 0 { 1 } else { 0 }));
                }
            }
        }
        for s in 0_i32..4 {
            let len: i32 = if s < 2 { q.hz.get() } else { q.hx.get() };
            for o in (-len + 1..len).step_by(2) {
                if o.abs() < 2 || self.r.next() > 0.30 { continue; }
                let x: i32 = q.x.get() + (if s < 2 { Dungeon::st().DX[s] * q.hx.get() } else { o });
                let z: i32 = q.z.get() + (if s < 2 { o } else { Dungeon::st().DZ[s] * q.hz.get() });
                let y: i32 = q.y.get() + min(q.h.get() - 2, 3);
                if self.vol.get(x + Dungeon::st().DX[s], y, z + Dungeon::st().DZ[s]) == Dungeon::NONE || !self.solid(x + Dungeon::st().DX[s], y, z
                    + Dungeon::st().DZ[s]) { continue; }
                self.air(x, y, z, Props::at_3(if self.type_.get() == Type::FORGE { Props::CHAIN } else { Props::BANNER }, s ^ 1,
                    if self.site.foe.get() == actor::Kind::GRUK { 14 } else { dye }));
            }
        }
        if q.use_.get() != Use::ENTRY && !tower {
            {
                let mut i: i32 = 0;
                while i < 2 + q.hx.get() {
                    'c9: {
                        let x: i32 = q.x.get() + self.r.set_next(q.hx.get() * 2 + 1) - q.hx.get();
                        let z: i32 = q.z.get() + self.r.set_next(q.hz.get() * 2 + 1) - q.hz.get();
                        if min((x - q.x.get()).abs(), (z - q.z.get()).abs()) < 2 && self.r.set_next(3) > 0 { break 'c9; }
                        if i % 3 == 0 {
                            {
                                let mut k: i32 = 0;
                                while k < 1 + self.r.set_next(3) {
                                    if q.h.get() > 5 && (x - q.x.get()).abs() + (z - q.z.get()).abs() > 1 { self.air(x, q.y.get() + q.h.get() - 1 - k, z,
                                        Props::at(Props::CHAIN, self.r.set_next(4))); }
                                    k += 1;
                                }
                            }
                        } else if self.r.set_next(2) == 0 {
                            self.free(x, q.y.get(), z, Blueprint::sh(if self.r.set_next(2) == 0 { Blocks::COBBLE } else { self.type_.get().wall.get() },
                                Blocks::S_SLAB));
                        } else {
                            self.free(x, q.y.get(), z, if self.type_.get() == Type::TEMPLE
                                || self.type_.get() == Type::CRYPT { if self.r.set_next(3) == 0 { Blocks::FERN } else { Props::at(Props::BONEPILE,
                                self.r.set_next(4)) } } else { Props::at(Props::BONEPILE, self.r.set_next(4)) });
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    pub fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        let v: i32 = self.vol.get(x, y, z);
        v != Dungeon::NONE && Blocks::st().SOLID[v & 255] && !Props::is(v & 255)
    }
    pub fn air(&self, x: i32, y: i32, z: i32, v: i32) {
        if self.vol.get(x, y, z) == Blocks::AIR { self.vol.set(x, y, z, v); }
    }
    pub fn vaultless(&self) -> bool {
        for q in self.rooms.look() {
            if q.use_.get() == Use::VAULT { return false; }
        }
        true
    }
    /// Something of the place itself reaches into the room, and lights it.
    pub fn grown(&self, q: &Ref<Room>, n: i32) {
        let w: f64 = if q.hx.get() > 4 { 0.33 } else { 0.19 };
        let a: f64 = self.r.set_next(4) as f64 * 1.5708 + 0.7854 + (self.r.next() * 2. - 1.) * w;
        let x: f64 = q.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * (q.hx.get() as f64 + 0.1);
        let z: f64 = q.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * (q.hz.get() as f64 + 0.1);
        // between the doors
        let ix: f64 = (q.x.get() as f64 + 0.5 - x) * 0.10;
        let iz: f64 = (q.z.get() as f64 + 0.5 - z) * 0.10;
        match self.type_.get() {
            Type::CRYSTAL => {
                let id: i32 = if self.r.set_next(3) == 0 { Blocks::CRYSTAL_PINK } else { Blocks::CRYSTAL_CYAN };
                let tall: f64 = (if n % 3 == 0 { 3.4 } else { 1.6 }) + self.r.next() * 1.6;
                if n % 4 == 3 { self.grow(x, q.y.get() as f64 + q.h.get() as f64 * 0.9, z, ix, -1., iz, tall, 0.8, 0.12, id); } else {
                    self.grow(x, q.y.get() as f64 - 0.8, z, ix, 1., iz, tall, 0.85, 0.12, id);
                    self.grow(x, q.y.get() as f64 - 0.8, z, ix * 4. + 0.3, 1., iz * 4. - 0.3, tall * 0.55, 0.55, 0.1, id);
                }
            }
            Type::ICE => {
                if n % 3 == 0 { self.grow(x, (q.y.get() - 1) as f64, z, 0., 1., 0., (q.h.get() + 3) as f64, 1., 0.8, Blocks::ICE); } else {
                    self.grow(x, q.y.get() as f64 - 0.8, z, ix, 1., iz, 1.6 + self.r.next() * 1.7, 0.62, 0.1, Blocks::CRYSTAL_CYAN);
                }
            }
            Type::ROOTS => {
                self.grow(x, (q.y.get() + q.h.get()) as f64, z, ix, -1.3, iz, q.h.get() as f64 + 1.5, 0.75, 0.35, Blocks::ANCIENTWOOD);
                let fy: i32 = self.floor(x as i32, z as i32, q.y.get() + 2);
                if fy > 0 { self.vol.set(x as i32, fy, z as i32, Blocks::GLOWCAP); }
            }
            Type::HIVE => {
                if n % 3 == 0 {
                    self.grow(x, (q.y.get() - 1) as f64, z, 0., 1., 0., (q.h.get() + 3) as f64, 1.05, 0.7, Blocks::COMB);
                } else if n % 3 == 1 {
                    self.eggs(q.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * q.hx.get() as f64 * 0.7, q.y.get() as f64, q.z.get() as f64 + 0.5
                        + hpcore::exact::sin(a) * q.hz.get() as f64 * 0.7, if q.use_.get() == Use::BOSS { 5 } else { 3 });
                } else {
                    self.grow(x, q.y.get() as f64 + q.h.get() as f64 * 0.9, z, ix, -1., iz, 2. + self.r.next() * 1.6, 0.7, 0.12, Blocks::COMB);
                    self.grow(q.x.get() as f64 + 0.5 + hpcore::exact::cos(a + 0.6) * q.hx.get() as f64 * 0.6, (q.y.get() + q.h.get()) as f64, q.z.get() as f64
                        + 0.5 + hpcore::exact::sin(a + 0.6) * q.hz.get() as f64 * 0.6, 0., -1., 0., 1.6 + self.r.next(), 0.5, 0.1, Blocks::COMB);
                }
            }
            Type::MINE => {
                let p: Arr<i32> = self.wallside(q);
                if !p.is_null() {
                    self.vol.set(p[0], p[1], p[2], Blueprint::sh(Blocks::LOG_PINE, Blocks::S_FENCE));
                    self.vol.set(p[0], p[1] + 1, p[2], Blocks::LANTERN);
                }
            }
            _ => {
                self.grow(x, q.y.get() as f64 - 0.8, z, ix, 1., iz, 1.4 + self.r.next() * 1.4, 0.7, 0.15, Blocks::STONE);
                let p: Arr<i32> = self.wallside(q);
                if !p.is_null() && self.r.set_next(2) == 0 { self.vol.set(p[0], p[1], p[2], Blocks::GLOWCAP); }
            }
        }
    }
    pub fn ore(&self, q: &Ref<Room>, mut n: i32) {
        let l: Arr<i32> = if self.type_.get() == Type::HIVE { arr![Blocks::AMBER] } else if self.site.might.get() < 0.4 { arr![Blocks::COPPER, Blocks::IRON,
            Blocks::COAL, Blocks::IRON] } else if self.site.might.get() < 0.8 { arr![Blocks::IRON, Blocks::GOLD, Blocks::SAPPHIRE,
            Blocks::PESO_ORE] } else { arr![Blocks::GOLD, Blocks::DIAMOND, Blocks::LUMINITE, Blocks::PESO_DEEP] };
        {
            let mut i: i32 = 0;
            while i < n * 4 && n > 0 {
                'c10: {
                    let x: i32 = q.x.get() + self.r.set_next(q.hx.get() * 2 + 5) - q.hx.get() - 2;
                    let z: i32 = q.z.get() + self.r.set_next(q.hz.get() * 2 + 5) - q.hz.get() - 2;
                    let y: i32 = q.y.get() + self.r.set_next(5);
                    let k: i32 = self.vol.at(x, y, z);
                    if k < 0 || self.vol.v[k] as i32 != self.type_.get().wall.get() || self.vol.r[k] as i32 <= 0 { break 'c10; }
                    self.vol.v.set(k, l[self.r.set_next(l.len())] as i16);
                    n -= 1;
                }
                i += 1;
            }
        }
    }
    /// The room where the story lies open: the thing that wants its due, and the pages that tell of it.
    pub fn heart(&self, q: &Ref<Room>) {
        let id: i32 = if self.site.foe.get() == actor::Kind::WOLF { Props::BONEPILE } else if self.site.foe.get() == actor::Kind::GRUK { Props::TROUGH } else if self.site.foe.get() == actor::Kind::GLOB { Props::CAULDRON } else if self.site.foe.get() == actor::Kind::SKITTER { Props::HIVE } else { Props::ALTAR };
        let mut y: i32 = if self.type_.get().wild.get() { self.floor(q.x.get(), q.z.get(), q.y.get() + 2) } else { q.y.get() };
        if y < 0 { y = q.y.get(); }
        self.vol.set(q.x.get(), y, q.z.get(), Props::at(id, 3));
        self.vol.set(q.x.get(), y - 1, q.z.get(), Blocks::RUNESTONE);
        self.heart.set(arr![q.x.get(), y, q.z.get()]);
        let mut s: i32 = 0;
        for k in 0..4 {
            if q.doors[k] == 0 { s = k; }
        }
        let mut at: Arr<i32> = Arr::NULL;
        {
            let mut d: i32 = 2;
            while d < 5 && at.is_null() {
                let x: i32 = q.x.get() + Dungeon::st().DX[s] * d + (if Dungeon::st().DX[s] == 0 { 1 } else { 0 });
                let z: i32 = q.z.get() + Dungeon::st().DZ[s] * d + (if Dungeon::st().DZ[s] == 0 { 1 } else { 0 });
                let fy: i32 = if self.type_.get().wild.get() { self.floor(x, z, q.y.get() + 2) } else { q.y.get() };
                if fy >= 0 && self.open(x, fy, z) && !self.open(x, fy - 1, z) { at = arr![x, fy, z]; }
                d += 1;
            }
        }
        if at.is_null() { at = arr![q.x.get() + 2, y, q.z.get() + 1]; }
        self.vol.set(at[0], at[1], at[2], Props::at(Props::LECTERN, s ^ 1));
        self.book.set(at.clone());
        self.put(q, if self.type_.get().wild.get() && self.type_.get() != Type::MINE { Blocks::GLOWCAP } else { Props::CANDLES },
            if self.type_.get() == Type::ROOTS { 7 } else { 3 });
        self.put(q, Props::VASES, 1);
    }
    // ------------------------------------------------------------ walking through it
    pub fn passable(v: i32, bars: bool) -> bool {
        let id: i32 = v & 255;
        v != Dungeon::NONE && (id == Blocks::AIR || id == Blocks::WATER || !Blocks::st().SOLID[id] || id == Props::SPIKES || id == Props::WEB
            || id == Props::CANDLES || id == Props::RUG || Props::hangs(id) || id == Props::BARS && bars)
    }
    pub fn feet(&self, x: i32, y: i32, z: i32, bars: bool) -> bool {
        let i: i32 = self.vol.at(x, y, z);
        i >= 0 && Dungeon::passable(self.vol.v[i] as i32 & 0xffff, bars) && (self.vol.r[i] as i32 == 0 || (self.vol.r[i] as i32) < -20) && self.vol.get(x,
            y - 1, z) != Dungeon::NONE
    }
    /// The first place under a roof when one comes from outside, or null.
    pub fn start(&self) -> Arr<i32> {
        let e: Ref<Room> = self.rooms.get(0);
        if self.type_.get() == Type::TOWER {
            return arr![self.site.x.get() + (self.door.peek()[0] - self.site.x.get()).signum() * 5, self.top.get(), self.site.z.get()
                + (self.door.peek()[2] - self.site.z.get()).signum() * 5];
        }
        if !self.type_.get().wild.get() { return arr![e.x.get() + 2, self.top.get() - 3, e.z.get() - 3]; }
        for y in (self.top.get() - 9 + 1..=self.top.get() + 3).rev() {
            if self.feet(self.site.x.get(), y, self.site.z.get(), false) && !self.feet(self.site.x.get(), y - 1, self.site.z.get(),
                false) { return arr![self.site.x.get(), y, self.site.z.get()]; }
        }
        Arr::NULL
    }
    /// Every place a walker can get to, with the bars open or shut.
    pub fn walk_1(&self, bars: bool) -> Set<i64> {
        let seen: Set<i64> = Set::new();
        let from: Arr<i32> = self.start();
        if from.is_null() { return seen; }
        let q: Deque<Arr<i32>> = Deque::new();
        q.add(from.clone());
        seen.add(Game::key(from[0], from[1], from[2]));
        while !q.is_empty() {
            let c: Arr<i32> = q.poll();
            for e in 0..4 {
                for up in (-4..=1).rev() {
                    let x: i32 = c[0] + Dungeon::st().DX[e];
                    let y: i32 = c[1] + up;
                    let z: i32 = c[2] + Dungeon::st().DZ[e];
                    if up == 1 && !self.feet(c[0], c[1] + 2, c[2], bars) || !self.feet(x, y, z, bars) || !self.feet(x, y + 1, z, bars) || self.feet(x, y - 1,
                        z, bars) { continue; }
                    let mut clear: bool = true;
                    {
                        let mut k: i32 = y;
                        while k < c[1] {
                            clear &= self.feet(x, k + 1, z, bars);
                            k += 1;
                        }
                    }
                    if !clear { continue; }
                    if seen.add(Game::key(x, y, z)) { q.add(arr![x, y, z]); }
                    break;
                }
            }
        }
        seen
    }
    pub fn people(&self, f: &Ref<gen_::Feature>, face: i32) {
        self.reach.set(self.walk_1(true));
        let main: actor::Kind = self.site.foe.get();
        let m: f64 = self.site.might.get();
        let magic: bool = main == actor::Kind::BONELING;
        let mut guard: Ref<Room> = Ref::NULL;
        let mut boss: Ref<Room> = Ref::NULL;
        for q in self.rooms.look() {
            if q.use_.get() == Use::GUARD { guard = q.clone(); }
            if q.use_.get() == Use::BOSS { boss = q.clone(); }
        }
        let golem: bool = self.type_.get() == Type::CRYSTAL || self.type_.get() == Type::FORGE || self.type_.get() == Type::BUNKER
            || self.type_.get() == Type::ICE && m > 0.5;
        if !guard.is_null() {
            self.add(&guard, if golem { actor::Kind::GOLEM } else if self.type_.get() == Type::CRYPT { actor::Kind::SEXTON } else { main }, Dungeon::WARDEN, m
                + 0.35, &cat!(self.title(), " Warden"));
        }
        self.add(&boss, if self.type_.get() == Type::CRYSTAL || self.type_.get() == Type::FORGE
            || self.type_.get() == Type::BUNKER { actor::Kind::GOLEM } else if self.type_.get() == Type::HIVE { actor::Kind::QUEEN } else if self.type_.get() == Type::TOWER || self.type_.get() == Type::CRYPT && m > 0.45 { actor::Kind::LICH } else { main }, Dungeon::BOSS, m + 0.8, &self.keeper());
        // the warden is bit 0 and the keeper bit 1, see lock()
        if guard.is_null() {
            let b: Ref<Dweller> = self.dwellers.get(0);
            b.id.set(1);
        }
        for q in self.rooms.look() {
            let n: i32 = (match q.use_.get() {
                Use::ENTRY | Use::HEART | Use::VAULT => { 0 }
                Use::STORE => { 1 }
                Use::GUARD => { 1 + (if m > 0.5 { 1 } else { 0 }) }
                Use::BOSS => { if self.type_.get() == Type::DEN { 2 } else { 1 + (m * 1.8) as i32 } }
                _ => { 1 + self.r.set_next(2) + (if m > 0.7 { 1 } else { 0 }) }
            }) + (if self.type_.get() == Type::HIVE && q.use_.get() != Use::ENTRY && q.use_.get() != Use::HEART && q.use_.get() != Use::VAULT { 1 } else { 0 });
            for i in 0..n {
                let odd: bool = self.r.next() < 0.28;
                let k: actor::Kind = if !odd || self.type_.get() == Type::DEN || self.type_.get() == Type::HIVE { main } else {
                    match self.type_.get() {
                        Type::TEMPLE => { if self.r.next() < 0.5 { actor::Kind::WAX } else { actor::Kind::GLOB } }
                        Type::MINE | Type::BUNKER => { actor::Kind::GUTTER }
                        Type::CRYSTAL | Type::FORGE => { actor::Kind::GLOB }
                        Type::ROOTS | Type::FORT => { if main == actor::Kind::GLOB { actor::Kind::BONELING } else { main } }
                        Type::ICE => { if m > 0.3 { actor::Kind::LYNX } else { actor::Kind::WOLF } }
                        Type::CRYPT => { actor::Kind::HOUND }
                        _ => { main }
                    }
                };
                let caster: bool = magic && k == main && self.r.next() < (if self.type_.get() == Type::TOWER { 0.5 } else { 0.24 });
                self.add(q, k, if caster { Dungeon::SORCERER } else { Dungeon::PLAIN }, m * (0.6 + self.r.next() * 0.5), &Str::NULL);
            }
        }
        if self.type_.get() == Type::FORT || self.type_.get() == Type::DEN || self.type_.get() == Type::HIVE || !self.site.town.peek().is_null()
            && self.type_.get() != Type::TOWER {
            for i in 0..2 {
                let a: f64 = self.r.next() * 6.283;
                let d: f64 = 11. + self.r.next() * 4.;
                let x: f64 = self.door.peek()[0] as f64 + hpcore::exact::cos(a) * 4.;
                let z: f64 = self.door.peek()[2] as f64 + hpcore::exact::sin(a) * 4.;
                let w: Ref<Dweller> = Dweller::new();
                w.x.set(x + 0.5);
                w.z.set(z + 0.5);
                w.y.set((if self.site.deep.get() {
                    max(self.top.get(), self.floor(w.x.get().floor() as i32, w.z.get().floor() as i32, self.top.get() + 2))
                } else { self.g.ground_y(w.x.get(), w.z.get()) + 1 }) as f64);
                w.kind.set(main);
                w.breed.set(self.breed.get());
                w.might.set(m * 0.6);
                w.id.set(min(62, self.dwellers.size() + 1));
                w.out.set(true);
                self.dwellers.add(w.clone());
            }
        }
    }
    pub fn add(&self, q: &Ref<Room>, k: actor::Kind, role: i32, might: f64, name: &Str) {
        if self.dwellers.size() > 58 { return; }
        let w: Ref<Dweller> = Dweller::new();
        w.kind.set(k);
        w.role.set(role);
        w.might.set(might);
        w.name.set(name.clone());
        w.breed.set(if k == actor::Kind::WOLF && self.type_.get() != Type::ICE || k == actor::Kind::LYNX || k == actor::Kind::HOUND || k == actor::Kind::GUTTER
            || k == actor::Kind::WAX || k == actor::Kind::SEXTON || k == actor::Kind::GRUK { Breed::PLAIN } else { self.breed.get() });
        for tr in 0..60 {
            let hx: i32 = max(1, q.hx.get() - 1);
            let hz: i32 = max(1, q.hz.get() - 1);
            let x: i32 = q.x.get() + self.r.set_next(hx * 2 + 1) - hx;
            let z: i32 = q.z.get() + self.r.set_next(hz * 2 + 1) - hz;
            let y: i32 = if self.type_.get().wild.get() { self.floor(x, z, q.y.get() + 2) } else { q.y.get() };
            if y < 0 || !self.reach.peek().contains(&Game::key(x, y, z)) || !self.open(x, y, z) || !self.open(x, y + 1, z) || !self.open(x, y + 2, z)
                || self.open(x, y - 1, z) || self.vol.get(x, y - 1, z) == Blocks::LAVA || self.vol.get(x, y - 1, z) == Blocks::WATER
                || self.type_.get() == Type::TOWER && !Dungeon::in_(x - self.site.x.get(), z - self.site.z.get()) { continue; }
            if tr < 30 && (k == actor::Kind::GOLEM || role == Dungeon::BOSS) {
                let mut tight: bool = false;
                for b in -1..=1 {
                    for a in -1..=1 { tight |= !self.open(x + a, y, z + b) || !self.open(x + a, y + 2, z + b); }
                }
                if tight { continue; }
            }
            w.x.set(x as f64 + 0.5);
            w.y.set(y as f64);
            w.z.set(z as f64 + 0.5);
            w.id.set(if role == Dungeon::WARDEN { 0 } else if role == Dungeon::BOSS { 1 } else { self.dwellers.size() + 1 });
            self.dwellers.add(w.clone());
            return;
        }
        w.x.set(q.x.get() as f64 + 0.5);
        w.y.set(q.y.get() as f64);
        w.z.set(q.z.get() as f64 + 1.5);
        w.id.set(if role == Dungeon::WARDEN { 0 } else if role == Dungeon::BOSS { 1 } else { self.dwellers.size() + 1 });
        self.dwellers.add(w.clone());
    }
    pub fn title(&self) -> Str {
        match self.type_.get() {
            Type::DEN => { s!("Den") }
            Type::CRYPT => { s!("Crypt") }
            Type::FORT => { s!("Gate") }
            Type::MINE => { s!("Shaft") }
            Type::TEMPLE => { s!("Temple") }
            Type::CRYSTAL => { s!("Crystal") }
            Type::ICE => { s!("Frost") }
            Type::FORGE => { s!("Forge") }
            Type::ROOTS => { s!("Root") }
            Type::TOWER => { s!("Spire") }
            Type::HIVE => { s!("Hive") }
            Type::BUNKER | Type::REFUGE => { s!("Shelter") }
            Type::CATACOMB => { s!("Crypt") }
            Type::ABBEY => { s!("Abbey") }
            Type::MINT => { s!("Mint") }
            Type::EMBER => { s!("Foundry") }
            Type::SIGNAL => { s!("Signal") }
            _ => unreachable!(),
        }
    }
    pub fn keeper(&self) -> Str { self.keeper.get() }
    pub fn keepers(type_: Type) -> Arr<Str> {
        match type_ {
            Type::DEN => { arr![s!("Old Greypelt"), s!("Mother Longtooth"), s!("Lame Moonhowl")] }
            Type::CRYPT => { arr![s!("Sir Marrow"), s!("Lady Ossary"), s!("The Unburied Judge")] }
            Type::FORT => { arr![s!("Chief Brakka"), s!("Gurn Ironbelly"), s!("Ugga Wallbreaker")] }
            Type::MINE => { arr![s!("Foreman Grubb"), s!("Dig-Boss Mokka"), s!("Old Lampjaw")] }
            Type::TEMPLE => { arr![s!("The Drowned Reader"), s!("Brother Silt"), s!("The Ninth Priest")] }
            Type::CRYSTAL => { arr![s!("The Singing Colossus"), s!("Facet"), s!("The Slow Heart")] }
            Type::ICE => { arr![s!("The Winter Warden"), s!("Rimebeard"), s!("The Pale Steward")] }
            Type::FORGE => { arr![s!("Cinderheart"), s!("The Last Bellows"), s!("Anvilfather")] }
            Type::ROOTS => { arr![s!("Rootmaw"), s!("The Green Hunger"), s!("Mossmother")] }
            Type::TOWER => { arr![s!("The Last Stargazer"), s!("Magister Umbra"), s!("The Night Clerk")] }
            Type::HIVE => { arr![s!("Mother Amber"), s!("The Ninth Queen"), s!("Old Thousandfold")] }
            Type::BUNKER => { arr![s!("The Night Shift"), s!("Doorman Twelve"), s!("The Caretaker")] }
            Type::CATACOMB => { arr![s!("The Ashen Prior"), s!("Sister Cinder"), s!("The Last Cantor")] }
            Type::ABBEY => { arr![s!("The Garden Below"), s!("Old Taproot"), s!("The Cellarer")] }
            Type::MINT => { arr![s!("The Drowned Paymaster"), s!("Assayer Brine"), s!("The False Coin")] }
            Type::REFUGE => { arr![s!("The Quartermaster"), s!("Watchman Zero"), s!("The Last Shift")] }
            Type::EMBER => { arr![s!("The Slag Foreman"), s!("Number Nine Furnace"), s!("The Iron Tally")] }
            Type::SIGNAL => { arr![s!("The Listener"), s!("Captain Static"), s!("The White Noise")] }
            _ => unreachable!(),
        }
    }
    // ------------------------------------------------------------ the past
    pub fn story(&self, q: &Arr<i32>) {
        let who: Str = Mob::st().NAMES[q[0]].clone();
        let where_: Str = if !self.site.town.peek().is_null() { self.site.town.peek().name.get() } else { self.g.S.planet.region(self.site.x.get() as f64,
            self.site.z.get() as f64, 1.) };
        let boss: Str = self.keeper.put(Dungeon::keepers(self.type_.get())[q[1]].clone());
        let years: i32 = q[2];
        self.relic.set(arr![s!("silver bell"), s!("wedding crown"), s!("blue lantern"), s!("book of names"), s!("ivory comb"), s!("first spade"),
            s!("golden scales"), s!("little flute")][q[3]].clone());
        let few: Str = if !self.site.town.peek().is_null() { cat!("the people of ", where_) } else { s!("travellers") };
        let p: Arr<Str> = match self.type_.get() {
            Type::DEN => {
                arr![cat!("Shepherd ", who, "'s notes: The wolves had these caves long before ", where_,
                    " had a name. They took deer and left our sheep alone."), cat!("Then the deer were hunted thin. ", boss,
                    " leads a pack that is only bones and hunger. They come at night because there is nothing else to eat."),
                    s!("I think they would stay away if somebody fed them. Fresh raw meat on the old bone heap, enough for all of them.")]
            }
            Type::CRYPT => {
                arr![cat!("Here ", who, " laid the fallen of ", where_, " to rest, ", years, " years ago, each with a name and a light."),
                    cat!("Robbers broke in and took the ", self.relic.get(), " from the altar. That night the dead got up to look for it. ", boss,
                    " has not lain down since."), cat!("They do not hate the living. They search. Lay the ", self.relic.get(),
                    " back on the altar and they will sleep.")]
            }
            Type::FORT => {
                arr![cat!(who, " of ", where_, " built this fort ", years, " years ago to guard the road. When the road moved, the soldiers left."),
                    cat!("The gruks came in from a hard winter and found a roof. ", boss, " counts everything that passes as owed to the fort."),
                    cat!("A gruk keeps a bargain to the letter. Whoever pays the toll into the trough may pass, and so may ", few, ".")]
            }
            Type::MINE => {
                arr![cat!("Ledger of ", who, ": ", years, " cartloads this season. The seam runs deeper than anybody hoped."),
                    cat!("The owners left without paying the diggers. The gruks who dug here kept the mine as their wages, and ", boss, " keeps the tally."),
                    s!("Pay what the owners owed into the trough, and the tally is closed. I would have done it, had they left me a coin.")]
            }
            Type::TEMPLE => {
                arr![cat!("The readers of ", where_, " built this temple ", years, " years ago to ask the water what was coming."),
                    cat!("The water told them. They stayed when it rose, and they are reading still. ", boss, " will not end a service that lacks its ",
                    self.relic.get(), "."), cat!("Return the ", self.relic.get(), " to the altar. Then the service can end and the readers can go.")]
            }
            Type::CRYSTAL => {
                arr![cat!("Journal of ", who, ": the stones here hum. ", years, " steps down they answer when you sing."),
                    cat!("We cut a cartload and the hum turned into a groan. Something put itself together out of what was left. We call it ", boss, "."),
                    s!("It wants its light back. Luminite in the basin: the crystals drink it, and the groaning stops.")]
            }
            Type::ICE => {
                arr![cat!(who, " had this vault cut ", years, " years ago, to keep the seeds and names of ", where_, " safe from the great thaw."),
                    cat!("The stewards swore to guard it until the ", self.relic.get(), " came back from the south. It never came. ", boss,
                    " froze at the post and guards it still."), cat!("The oath is simple. Bring the ", self.relic.get(),
                    " to the altar, and the watch is over.")]
            }
            Type::FORGE => {
                arr![cat!("Master ", who, " lit this forge ", years, " years ago with fire from under the mountain. It made the best blades in ", where_, "."),
                    cat!("When the master died nobody told the fire. ", boss, " still hammers, and the embers run after everyone who might be the next master."), s!("Feed the quenching basin with luminite. It is the only light that fire bows to.")]
            }
            Type::ROOTS => {
                arr![cat!("The old tree of ", where_, " was ", years, " years old when ", who, " cut it down for a hall that was never built."),
                    cat!("The roots did not notice. They still drink, and what they cannot drink turns to slime and walks. ", boss, " grew fat on it."),
                    s!("Clean light would heal the spring. Put luminite into the basin where the roots drink, and the slime runs clear.")]
            }
            Type::TOWER => {
                arr![cat!("Magister ", who, " raised this spire ", years, " years ago to count the stars over ", where_, ". One was missing."),
                    cat!("The counting never ended. The clerks grew thin, then thinner. ", boss,
                    " starts again from one every night and strikes down whoever interrupts."), cat!("The missing star is no star at all, it is the ",
                    self.relic.get(), " of the magister. Put it on the altar and the count comes out even.")]
            }
            Type::HIVE => {
                arr![cat!("Beekeeper ", who, " of ", where_, ": I followed one of my own bees down here, ", years,
                    " years ago. The great ones let her pass. They let me pass too."),
                    cat!("We traded. They like the honey of the open land, and wax grows down here like bread. Then others came with torches and took the comb and gave nothing. ", boss, " has shut the hive since."), s!("I left them a skep of my own to remember me by. Fill it with honey, and they will know that somebody up there still keeps the bargain.")]
            }
            Type::BUNKER => {
                arr![cat!("Shift book of ", who, ": ", years, " years ago the mountain smoked for a whole summer, and ", where_,
                    " dug this shelter. There is bread for four hundred and room for sixty."),
                    cat!("The smoke cleared. We went up one by one to look, and nobody told the machines that it was over. ", boss,
                    " still locks up every evening and counts who is missing."), s!("It goes by the light in the great basin. While the basin is dark, it is night, and at night the doors stay shut. Put luminite into it, and it will be morning.")]
            }
            Type::CATACOMB => {
                arr![cat!("Ash fell on ", where_, " for nine days, and ", who, " carried the dead below, ", years,
                    " years ago. A choir was walled off so that nobody would sing for them too early."),
                    s!("The choir opens to whoever rings for the three saints in the order in which they walk. The fresco in the scriptorium shows the order. Each saint in the chapels has a stone behind it, and each bell has the same kind of stone."), cat!("A false note does no harm, it only begins the procession again. ", boss, " waits in the reliquary and keeps what was given for the dead.")]
            }
            Type::ABBEY => {
                arr![cat!("Brother ", who, " led water through the abbey of ", where_, " to keep one root alive, ", years,
                    " years ago. The root is as wide as a house now and holds the garden shut."),
                    s!("It lets go when it drinks. The water comes in at the east wing, crosses below the cloister and must reach the garden through the west wing. Turn the bent channels. If water leaks or runs into a grate, the root stays dry."), cat!("Whoever loses the thread can let all channels fall back at once. ", boss, " sleeps under the seeds of everything that ever grew here.")]
            }
            Type::MINT => {
                arr![cat!("Paymaster ", who, ": the river found the mint of ", where_, " in one night, ", years,
                    " years ago. We could drain one floor at a time and never both."),
                    s!("The die for gate tokens still lies on the east floor, and the press stands on the west floor. The sluice moves the water from one to the other as often as you like. A token opens the strongroom."), cat!("The water never rises above the walk along the walls, so nobody has to drown for money. ", boss, " did not believe that.")]
            }
            Type::REFUGE => {
                arr![cat!("Refuge book, ", who, ": ", years, " days behind the door. The battery still gives two units. The archive reader takes one, the vault motor one, the pumps both."), s!("The reserve vault opens for somebody who is on record, once its shaft is dry. The archive writes a name down for good, and water that was pumped out stays out. So nothing has to run at the same time."), cat!("When the vault opens, the second hatch unlocks too. Go up and look at the sky for us. ", boss, " never let anybody.")]
            }
            Type::EMBER => {
                arr![cat!("Tally of ", who, ": ", years, " heats, and then the slag ran into the foundry. Steam cools it if the pressure is right, not more and not less."), s!("The feeds are rated 2, 3 and 4 and add up on the gauge. The old bypass leaks 1 and lets nothing hold, so shut it first. The gold mark shows what the foundry wants. The small valves by the locker are for practice."), cat!("Too much is no danger, the vent takes it all back. ", boss, " keeps the wages of the last heat in the vault behind.")]
            }
            Type::SIGNAL => {
                arr![cat!("Log of the white station, ", who, ": day ", years, ". The three masts were turned away when we were told to stop listening."),
                    s!("The plotting table shows where each mast has to look. The gold stone on it marks north. Each dial turns its mast by a quarter, and the light at the mast burns steadily when it is right."), cat!("I would like to know whether they still send. ", boss, " says that they do, and that we must never answer.")]
            }
            _ => unreachable!(),
        };
        p.copy_to(0, &self.pages, 0, 3);
        if self.type_.get().vault() {
            self.gift.set(self.gifts.put(0));
            self.gift_word.set(s!(""));
            return;
        }
        let m: i32 = 1 + (self.site.might.get() * 2.) as i32;
        match self.site.foe.get() {
            actor::Kind::SKITTER => {
                self.gift.set(Items::HONEY);
                self.gifts.set(3 + m * 2);
                self.gift_word.set(cat!(self.gifts.get(), " honey"));
            }
            actor::Kind::WOLF => {
                self.gift.set(Items::MEAT);
                self.gifts.set(5 + m * 2);
                self.gift_word.set(cat!(self.gifts.get(), " raw meat"));
            }
            actor::Kind::GRUK => {
                self.gift.set(Items::PESO);
                self.gifts.set(40 + m * 45);
                self.gift_word.set(cat!(self.gifts.get(), " pesoGems"));
            }
            actor::Kind::GLOB => {
                self.gift.set(Items::LUMINITE_GEM);
                self.gifts.set(1 + m / 2);
                self.gift_word.set(if self.gifts.get() == 1 { s!("a luminite") } else { cat!(self.gifts.get(), " luminites") });
            }
            _ => {
                self.gift.set(Items::RELIC);
                self.gifts.set(1);
                self.gift_word.set(cat!("the ", self.relic.get()));
            }
        }
    }
    /// Is a place inside the rooms and passages?
    pub fn holds(&self, x: f64, y: f64, z: f64) -> bool {
        let i: i32 = self.vol.at(x.floor() as i32, y.floor() as i32, z.floor() as i32);
        i >= 0 && self.vol.v[i] as i32 != Dungeon::NONE && (self.type_.get() == Type::TOWER || y < (self.top.get() - 2) as f64)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Type(pub i16);
#[derive(Default)]
pub struct TypeData {
    pub label: Fin<Str>,
    /// Grown or dug, with round walls, instead of built.
    pub wild: Fin<bool>,
    pub wall: Fin<i32>,
    pub floor: Fin<i32>,
    pub trim: Fin<i32>,
}
rt::kinds!(Type, TypeData, TypeStatics, "hp.Dungeon.Type", ["DEN", "CRYPT", "FORT", "MINE", "TEMPLE", "CRYSTAL", "ICE", "FORGE", "ROOTS", "TOWER", "HIVE",
    "BUNKER", "CATACOMB", "ABBEY", "MINT", "REFUGE", "EMBER", "SIGNAL"]);
/// What all of `Type` share.
#[derive(Default)]
pub struct TypeStatics { pub all: rt::shared::Kinds<Type, TypeData>, }
static TYPE_STATICS: rt::shared::Statics<TypeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Type {
    pub const DEN: Type = Type(0);
    pub const CRYPT: Type = Type(1);
    pub const FORT: Type = Type(2);
    pub const MINE: Type = Type(3);
    pub const TEMPLE: Type = Type(4);
    pub const CRYSTAL: Type = Type(5);
    pub const ICE: Type = Type(6);
    pub const FORGE: Type = Type(7);
    pub const ROOTS: Type = Type(8);
    pub const TOWER: Type = Type(9);
    pub const HIVE: Type = Type(10);
    /// Only in worlds of the WILDS generator.
    pub const BUNKER: Type = Type(11);
    /// From here on only in worlds of the REALMS generator, see core/src/realm/vault.rs.
    pub const CATACOMB: Type = Type(12);
    pub const ABBEY: Type = Type(13);
    pub const MINT: Type = Type(14);
    pub const REFUGE: Type = Type(15);
    pub const EMBER: Type = Type(16);
    pub const SIGNAL: Type = Type(17);
    #[inline]
    pub fn st() -> &'static TypeStatics { TYPE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TypeStatics) {
        st.all.make(18, Type);
        Type::DEN.construct(&s!("den"), true, Blocks::STONE, Blocks::DIRT, 0);
        Type::CRYPT.construct(&s!("crypt"), false, Blocks::BR_MOSSY, Blocks::COBBLE, Blocks::MARBLE);
        Type::FORT.construct(&s!("ruined fort"), false, Blocks::BR_STONE, Blocks::COBBLE, Blocks::LOG_OAK);
        Type::MINE.construct(&s!("lost mine"), true, Blocks::STONE, Blocks::DIRT, Blocks::LOG_PINE);
        Type::TEMPLE.construct(&s!("sunken temple"), false, Blocks::BR_SAND, Blocks::MARBLE, Blocks::RUNESTONE);
        Type::CRYSTAL.construct(&s!("crystal cave"), true, Blocks::SLATE, Blocks::SLATE, 0);
        Type::ICE.construct(&s!("ice vault"), true, Blocks::ICE, Blocks::SNOW, 0);
        Type::FORGE.construct(&s!("fire forge"), false, Blocks::BR_SLATE, Blocks::COBBLE, Blocks::M_COPPER);
        Type::ROOTS.construct(&s!("root maze"), true, Blocks::MOSS, Blocks::DIRT, 0);
        Type::TOWER.construct(&s!("sky tower"), false, Blocks::MARBLE, Blocks::P_BIRCH, Blocks::BR_SLATE);
        Type::HIVE.construct(&s!("great hive"), true, Blocks::COMB, Blocks::DIRT, 0);
        Type::BUNKER.construct(&s!("old bunker"), false, Blocks::BR_SLATE, Blocks::BR_STONE, Blocks::M_IRON);
        Type::CATACOMB.construct(&s!("ashen crypt"), false, Blocks::BR_STONE, Blocks::COBBLE, Blocks::MARBLE);
        Type::ABBEY.construct(&s!("rootbound abbey"), false, Blocks::BR_MOSSY, Blocks::COBBLE, Blocks::MOSS);
        Type::MINT.construct(&s!("flooded mint"), false, Blocks::BR_MOSSY, Blocks::COBBLE, Blocks::M_COPPER);
        Type::REFUGE.construct(&s!("silent refuge"), false, Blocks::BR_SLATE, Blocks::BR_STONE, Blocks::M_IRON);
        Type::EMBER.construct(&s!("emberworks"), false, Blocks::BR_SLATE, Blocks::COBBLE, Blocks::M_IRON);
        Type::SIGNAL.construct(&s!("white signal"), false, Blocks::BR_SLATE, Blocks::BR_STONE, Blocks::M_IRON);
    }
    pub fn construct(self, l: &Str, w: bool, wall: i32, floor: i32, trim: i32) {
        Fin::init(&self.label, l.clone());
        Fin::init(&self.wild, w);
        Fin::init(&self.wall, wall);
        Fin::init(&self.floor, floor);
        Fin::init(&self.trim, trim);
    }
    /// One of the six families with a puzzle.
    pub fn vault(self) -> bool { self.ordinal() > Type::BUNKER.ordinal() }
    /// Hidden better than others: nobody dug these to be found.
    pub fn hidden(self) -> bool { self.ordinal() >= Type::REFUGE.ordinal() }
}

/// What lives there takes after the place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Breed(pub i16);
#[derive(Default)]
pub struct BreedData {
    pub title: Fin<Str>,
    pub color: Fin<i32>,
}
rt::kinds!(Breed, BreedData, BreedStatics, "hp.Dungeon.Breed", ["PLAIN", "GRAVE", "EMBER", "FROST", "MOSS", "CRYSTAL", "TIDE", "STAR"]);
/// What all of `Breed` share.
#[derive(Default)]
pub struct BreedStatics { pub all: rt::shared::Kinds<Breed, BreedData>, }
static BREED_STATICS: rt::shared::Statics<BreedStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Breed {
    pub const PLAIN: Breed = Breed(0);
    pub const GRAVE: Breed = Breed(1);
    pub const EMBER: Breed = Breed(2);
    pub const FROST: Breed = Breed(3);
    pub const MOSS: Breed = Breed(4);
    pub const CRYSTAL: Breed = Breed(5);
    pub const TIDE: Breed = Breed(6);
    pub const STAR: Breed = Breed(7);
    #[inline]
    pub fn st() -> &'static BreedStatics { BREED_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BreedStatics) {
        st.all.make(8, Breed);
        Breed::PLAIN.construct(&s!(""), 0xffffff);
        Breed::GRAVE.construct(&s!("Grave"), 0xc8c4a8);
        Breed::EMBER.construct(&s!("Ember"), 0xff8a48);
        Breed::FROST.construct(&s!("Frost"), 0xa8dcff);
        Breed::MOSS.construct(&s!("Moss"), 0x8cc060);
        Breed::CRYSTAL.construct(&s!("Crystal"), 0x9cf0f0);
        Breed::TIDE.construct(&s!("Drowned"), 0x7ab8b4);
        Breed::STAR.construct(&s!("Star"), 0xb8a8ff);
    }
    pub fn construct(self, t: &Str, c: i32) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.color, c);
    }
}

/// Where it lies and who is behind it. Quick to work out, long before anybody comes near.
#[derive(Default)]
#[repr(C)]
pub struct Site {
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub seed: Var<i32>,
    pub type_: Var<Type>,
    pub name: Var<Str>,
    /// 0 for the first steps of a hero, 1 and more far out.
    pub might: Var<f64>,
    pub foe: Var<actor::Kind>,
    /// The town that suffers from it, or null.
    pub town: Var<Ref<town::Site>>,
    pub key: Var<i64>,
    /// Landmark type and grid cell.
    pub cell: Var<Arr<i32>>,
    /// Entered from a cave, not from the open land.
    pub deep: Var<bool>,
}
impl rt::Obj for Site {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 197, name: "hp.Dungeon$Site", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.type_, to);
        rt::cycles::see(&self.foe, to);
        rt::cycles::see(&self.town, to);
        rt::cycles::see(&self.cell, to);
    }
}
#[allow(dead_code)]
impl Site {
    pub fn new() -> Ref<Site> {
        let it = Ref::<Site>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn about(&self) -> Str {
        cat!(upper(self.type_.get().label.char_at(0)), self.type_.get().label.substring(1), if self.deep.get() { s!(" under the rock") } else { s!("") },
            if self.might.get() < 0.35 { s!("") } else if self.might.get() < 0.7 { s!(", dangerous") } else { s!(", deadly") })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Use(pub i16);
#[derive(Default)]
pub struct UseData {}
rt::kinds!(Use, UseData, UseStatics, "hp.Dungeon.Use", ["ENTRY", "HALL", "GUARD", "HEART", "STORE", "BOSS", "VAULT"]);
/// What all of `Use` share.
#[derive(Default)]
pub struct UseStatics { pub all: rt::shared::Kinds<Use, UseData>, }
static USE_STATICS: rt::shared::Statics<UseStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Use {
    pub const ENTRY: Use = Use(0);
    pub const HALL: Use = Use(1);
    pub const GUARD: Use = Use(2);
    pub const HEART: Use = Use(3);
    pub const STORE: Use = Use(4);
    pub const BOSS: Use = Use(5);
    pub const VAULT: Use = Use(6);
    #[inline]
    pub fn st() -> &'static UseStatics { USE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static UseStatics) { st.all.make(7, Use); }
    pub fn construct(self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Room {
    pub i: Var<i32>,
    pub j: Var<i32>,
    pub x: Var<i32>,
    pub z: Var<i32>,
    pub y: Var<i32>,
    pub hx: Var<i32>,
    pub hz: Var<i32>,
    pub h: Var<i32>,
    pub use_: Var<Use>,
    pub doors: Fin<Arr<i32>>,
}
impl rt::Obj for Room {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 199, name: "hp.Dungeon$Room", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.use_, to);
        rt::cycles::see(&self.doors, to);
    }
}
#[allow(dead_code)]
impl Room {
    /// Doors on -x +x -z +z.
    pub fn new(i: i32, j: i32, u: Use) -> Ref<Room> {
        let it = Ref::<Room>::alloc(); it.construct(i, j, u); it
    }
    pub fn construct(&self, i: i32, j: i32, u: Use) {
        Fin::init(&self.doors, Arr::<i32>::new(4));
        self.i.set(i);
        self.j.set(j);
        self.use_.set(u);
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Link {
    pub a: Var<Ref<Room>>,
    pub b: Var<Ref<Room>>,
    pub barred: Var<bool>,
}
impl rt::Obj for Link {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 200, name: "hp.Dungeon$Link", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.a, to);
        rt::cycles::see(&self.b, to);
    }
}
#[allow(dead_code)]
impl Link {
    pub fn new(a: &Ref<Room>, b: &Ref<Room>) -> Ref<Link> {
        let it = Ref::<Link>::alloc(); it.construct(a, b); it
    }
    pub fn construct(&self, a: &Ref<Room>, b: &Ref<Room>) {
        self.a.set(a.clone());
        self.b.set(b.clone());
    }
}

/// Somebody who lives here. id is the bit in the memory of the world.
#[derive(Default)]
#[repr(C)]
pub struct Dweller {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub kind: Var<actor::Kind>,
    pub breed: Var<Breed>,
    pub role: Var<i32>,
    pub id: Var<i32>,
    pub might: Var<f64>,
    pub name: Var<Str>,
    /// Stands watch outside.
    pub out: Var<bool>,
}
impl rt::Obj for Dweller {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 201, name: "hp.Dungeon$Dweller", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.kind, to);
        rt::cycles::see(&self.breed, to);
    }
}
#[allow(dead_code)]
impl Dweller {
    pub fn new() -> Ref<Dweller> {
        let it = Ref::<Dweller>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

/// Bars that open when everybody in need has fallen, or when there is peace.
#[derive(Default)]
#[repr(C)]
pub struct Lock {
    pub bars: Fin<List<Arr<i32>>>,
    pub need: Var<i64>,
    pub word: Var<Str>,
}
impl rt::Obj for Lock {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 202, name: "hp.Dungeon$Lock", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.bars, to); }
}
#[allow(dead_code)]
impl Lock {
    pub fn new() -> Ref<Lock> {
        let it = Ref::<Lock>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.bars, List::new()); }
}

/// Something of a puzzle that can be used, and the words for it.
#[derive(Default)]
#[repr(C)]
pub struct Act {
    pub at: Arr<i32>,
    pub stand: Arr<i32>,
    pub word: Str,
}
impl rt::Obj for Act {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 203, name: "hp.Dungeon$Act", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.stand, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.at, &o.at) && rt::Key::same(&self.stand, &o.stand) && rt::Key::same(&self.word, &o.word))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.at)), rt::Key::hash(&self.stand)), rt::Key::hash(&self.word)))
    }
}
#[allow(dead_code)]
impl Act {
    pub fn new(at: &Arr<i32>, stand: &Arr<i32>, word: &Str) -> Ref<Act> { Ref::new(Act { at: at.clone(), stand: stand.clone(), word: word.clone() }) }
}

/// A room of a deep place of realms: its middle on the floor, how far it reaches and its name.
#[derive(Default)]
#[repr(C)]
pub struct Hall {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub hx: i32,
    pub hz: i32,
    pub name: Str,
}
impl rt::Obj for Hall {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 204, name: "hp.Dungeon$Hall", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.x, &o.x) && rt::Key::same(&self.y, &o.y) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.hx, &o.hx)
            && rt::Key::same(&self.hz, &o.hz) && rt::Key::same(&self.name, &o.name))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.x)), rt::Key::hash(&self.y)),
            rt::Key::hash(&self.z)), rt::Key::hash(&self.hx)), rt::Key::hash(&self.hz)), rt::Key::hash(&self.name)))
    }
}
#[allow(dead_code)]
impl Hall {
    pub fn new(x: i32, y: i32, z: i32, hx: i32, hz: i32, name: &Str) -> Ref<Hall> { Ref::new(Hall { x, y, z, hx, hz, name: name.clone() }) }
}

// ------------------------------------------------------------ a box of voxels that is laid over the land
/// Cells that are NONE leave the land alone. r is 0 for plain blocks, otherwise the density of round rock.
#[derive(Default)]
#[repr(C)]
pub struct Vol {
    pub x0: Fin<i32>,
    pub y0: Fin<i32>,
    pub z0: Fin<i32>,
    pub w: Fin<i32>,
    pub h: Fin<i32>,
    pub d: Fin<i32>,
    pub v: Fin<Arr<i16>>,
    pub r: Fin<Arr<i8>>,
}
impl rt::Obj for Vol {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 205, name: "hp.Dungeon$Vol", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.r, to);
    }
}
#[allow(dead_code)]
impl Vol {
    pub fn new_6(x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) -> Ref<Vol> {
        let it = Ref::<Vol>::alloc(); it.construct_6(x0, y0, z0, x1, y1, z1); it
    }
    pub fn construct_6(&self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) {
        Fin::init(&self.x0, x0);
        Fin::init(&self.y0, max(3, y0));
        Fin::init(&self.z0, z0);
        Fin::init(&self.w, x1 - x0 + 1);
        Fin::init(&self.h, min(Blocks::H - 4, y1) - self.y0.get() + 1);
        Fin::init(&self.d, z1 - z0 + 1);
        Fin::init(&self.v, Arr::<i16>::new(self.w.get() * self.h.get() * self.d.get()));
        Fin::init(&self.r, Arr::<i8>::new(self.v.len()));
        self.v.fill(Dungeon::NONE as i16);
    }
    /// One that is finished: x0 y0 z0 w h d.
    pub fn new(b: &Arr<i32>, v: &Arr<i16>, r: &Arr<i8>) -> Ref<Vol> {
        let it = Ref::<Vol>::alloc(); it.construct(b, v, r); it
    }
    pub fn construct(&self, b: &Arr<i32>, v: &Arr<i16>, r: &Arr<i8>) {
        Fin::init(&self.x0, b[0]);
        Fin::init(&self.y0, b[1]);
        Fin::init(&self.z0, b[2]);
        Fin::init(&self.w, b[3]);
        Fin::init(&self.h, b[4]);
        Fin::init(&self.d, b[5]);
        Fin::init(&self.v, v.clone());
        Fin::init(&self.r, r.clone());
    }
    pub fn at(&self, mut x: i32, mut y: i32, mut z: i32) -> i32 {
        x -= self.x0.get();
        y -= self.y0.get();
        z -= self.z0.get();
        if x < 0 || y < 0 || z < 0 || x >= self.w.get() || y >= self.h.get() || z >= self.d.get() { -1 } else { y + self.h.get() * (x + self.w.get() * z) }
    }
    pub fn set(&self, x: i32, y: i32, z: i32, id: i32) {
        let i: i32 = self.at(x, y, z);
        if i < 0 { return; }
        if self.r[i] as i32 >= 0 || id != Blocks::AIR && Blocks::st().KIND[id & 255] as i32 != Blocks::K_FIX as i32
            && Blocks::st().KIND[id & 255] as i32 != Blocks::K_PLANT as i32 { self.r.set(i, 0); }
        // small things leave the round floor as it is
        self.v.set(i, id as i16);
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        let i: i32 = self.at(x, y, z);
        if i < 0 { Dungeon::NONE } else { self.v[i] as i32 & 0xffff }
    }
    pub fn rock(&self, x: i32, y: i32, z: i32, id: i32, dens: f64) {
        let i: i32 = self.at(x, y, z);
        if i < 0 { return; }
        self.v.set(i, (if dens > 0. { id } else { Blocks::AIR }) as i16);
        self.r.set(i, (round(max(-1., min(1., dens)) * 127.) as i32 | 1) as i8);
    }
    /// Lays the part that lies in a chunk over it.
    pub fn lay(&self, ck: &Ref<Chunk>, X0: i32, Z0: i32) {
        {
            let mut z: i32 = max(self.z0.get(), Z0);
            while z < min(self.z0.get() + self.d.get(), Z0 + Blocks::CS) {
                {
                    let mut x: i32 = max(self.x0.get(), X0);
                    while x < min(self.x0.get() + self.w.get(), X0 + Blocks::CS) {
                        let a: i32 = self.h.get() * (x - self.x0.get() + self.w.get() * (z - self.z0.get()));
                        let b: i32 = self.y0.get() + Blocks::H * (x - X0 + Blocks::CS * (z - Z0));
                        for y in 0..self.h.get() {
                            let id: i32 = self.v[a + y] as i32;
                            if id == Dungeon::NONE { continue; }
                            if self.r[a + y] as i32 != 0 { ck.D.get().set(b + y, self.r[a + y]); } else if Blocks::smooth(ck.T.get()[b
                                + y] as i32) { ck.D.get().set(b + y, -128_i32 as i8); }
                            ck.T.get().set(b + y, id as i16);
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
    }
}

pub type Field = dyn Fn(f64, f64, f64) -> f64;

