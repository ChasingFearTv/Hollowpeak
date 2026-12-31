#[allow(unused_imports)]
use crate::prelude::*;

/// The game's systems in Rust (see the core folder). Each replaces a piece of Java that stays beside it, gives exactly the same result
/// and is used whenever the library cannot be. -Dhp.core names the library, -Dhp.core=off plays without it.
pub struct Core;
/// What all of `Core` share.
#[derive(Default)]
pub struct CoreStatics {
    /// Tests turn this off to compare with Java.
    pub on: Vol<bool>,
    pub THERE: Fin<bool>,
    pub thinks: Var<bool>,
    pub now: Vol<Ref<Rules>>,
    // ------------------------------------------------------------ the world around the player
    pub ALL: Fin<Seg>,
    pub lock_: Monitor,
}
static CORE_STATICS: rt::shared::Statics<CoreStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Core {
    pub const VERSION: i32 = 17;
    /// What Rust can do for one creature, see Minds.
    pub const GO: i32 = 0;
    pub const SWUM: i32 = 1;
    pub const MIND: i32 = 2;
    pub const ROAM: i32 = 3;
    pub const DUEL: i32 = 4;
    pub const WOUND: i32 = 5;
    pub const HIT: i32 = 6;
    pub const AILS: i32 = 7;
    /// How many numbers a column of land has, in the order of Gen.read.
    pub const COLUMN: i32 = 28;
    #[inline]
    pub fn st() -> &'static CoreStatics { CORE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static CoreStatics) {
        Fin::init(&st.THERE, Core::load());
        Fin::init(&st.ALL, Seg::NULL.sized(i64::MAX));
    }
    pub fn load() -> bool {
        let v = crate::native::hp_version();
        if v != Core::VERSION {
            Ex::text(ExKind::IllegalState, &cat!("the simulation is version ", v, ", not ", Core::VERSION)).throw();
        }
        Core::records(); Solver::st().core.set(Bones::new().up_to::<Solver>().clone()); Core::st().on.set(true); true
    }
    /// From here on the simulation hands out the records of creatures.
    fn records() {
        Core::same(crate::native::hp_creature_slots(), &crate::engine::phys::body::Body::SLOTS); Core::same(crate::native::hp_thing_slots(),
            &crate::engine::phys::body::Body::THING);
        crate::engine::phys::body::Body::st().maker.set(Fun::of(std::sync::Arc::new(Pool0(true)))); crate::engine::phys::body::Body::st().things.set(Fun::of(std::sync::Arc::new(Pool0(false))));
        let all = actor::Kind::values(); let names = Str::join(&s!(" "), &List::of_arr(&all).map(|k| k.name())).get_bytes(); let d = Arr::<f64>::new(9 * all.len()); let mut i = 0;
        for k in all.iter() {
            for v in [k.walk.get(), k.run.get(), Wilds::reach(k), Wilds::chase(k), Wilds::wary(k, 6.), Wilds::wary(k, 3.), Wilds::wary(k, 0.),
                Mob::side_kind(k) as f64, ((if k.hunter() { 1 } else { 0 }) + (if k.prey() { 2 } else { 0 }) + (if k.proud() { 4 } else { 0 })
                + (if k.large() { 8 } else { 0 })) as f64] {
                d.set(i, v); i += 1;
            }
        }
        if unsafe { crate::native::hp_kinds(names.as_ptr() as _, names.len(), d.as_ptr() as _, all.len()) } != 1 { Ex::text(ExKind::IllegalState,
            &s!("the simulation knows other kinds of creatures")).throw(); }
        if crate::native::hp_scene_size() != Minds::SIZE * 100 + Minds::BLOW {
            Ex::text(ExKind::IllegalState, &s!("the game and the simulation do not agree on what a scene is")).throw();
        }
        Core::st().thinks.set(true);
    }
    fn same(name: *const u8, ours: &Str) {
        let s = Seg::at(name as usize).text(); if !s.equals(ours) {
            Ex::text(ExKind::IllegalState, &cat!("the game and the simulation do not agree on their records: ", s)).throw();
        }
    }
    pub fn thinks() -> bool { Core::st().thinks.get() }
    /// Runs this when nobody holds the owner any more.
    pub fn give(owner: &Any, r: &Fun<dyn Fn()>) { rt::shared::when_gone(owner, &r.clone()); }
    pub fn bad(t: &Ex) -> Ex {
        let mut r: Ex = Default::default();
        if ({ r = t.clone(); r.is(Catch::Runtime) }) { r.clone() } else { Ex::caused(ExKind::Runtime, t) }
    }
    pub fn of(a: &Arr<f64>) -> Seg { Seg::of(a) }
    /// The noise of a world as Rust keeps it, given back when nobody holds the owner any more.
    pub fn noise(owner: &Ref<Noise>, p: &Arr<i32>, gx: &Arr<f64>, gy: &Arr<f64>, g3: &Arr<i32>, mix: i32) -> Seg {
        {
            let s: Seg = Seg::at((unsafe {
                crate::native::hp_noise(Seg::of(p).ptr() as _, Core::of(gx).ptr() as _, Core::of(gy).ptr() as _, Seg::of(g3).ptr() as _, mix as _)
            }) as usize);
            rt::shared::when_gone(owner, &{
                let s = s.clone();
                fun!(move || {
                    { unsafe { crate::native::hp_noise_free(s.ptr() as _) }; }
                })
            });
            return s;
        }
    }
    pub fn lattice(n: &Ref<Noise>, x0: i32, z0: i32, ny: i32, lat: &Arr<Arr<f64>>) {
        {
            unsafe {
                crate::native::hp_lattice(n.core().ptr() as _, x0 as _, z0 as _, ny as _, Core::of(&lat[0]).ptr() as _, Core::of(&lat[1]).ptr() as _,
                    Core::of(&lat[2]).ptr() as _, Core::of(&lat[3]).ptr() as _)
            };
        }
    }
    /// col: height, overhang, steepness, roughness, heart of the mountain, halls. mode: 1 caves reach the open, 2 they keep away from it. chasms: three
    /// numbers each.
    pub fn column(n: &Ref<Noise>, lat: &Arr<Arr<f64>>, col: &Arr<f64>, chasms: &Arr<f64>, count: i32, x: i32, z: i32, ny: i32, y_g: i32, mode: i32, hold: i32,
        raw: &Arr<f64>, open: &Arr<i8>) {
        {
            unsafe {
                crate::native::hp_column(n.core().ptr() as _, Core::of(&lat[0]).ptr() as _, Core::of(&lat[1]).ptr() as _, Core::of(&lat[2]).ptr() as _,
                    Core::of(&lat[3]).ptr() as _, Core::of(col).ptr() as _, Core::of(chasms).ptr() as _, count as _, x as _, z as _, ny as _, y_g as _,
                    mode as _, hold as _, Core::of(raw).ptr() as _, Seg::of(open).ptr() as _)
            };
        }
    }
    /// A world as Rust keeps it, given back when nobody holds the owner any more.
    pub fn world(owner: &Ref<gen_::Shared>, style: &Arr<f64>) -> Seg {
        {
            let s: Seg = Seg::at((unsafe {
                crate::native::hp_world(owner.n.core().ptr() as _, Seg::copy_of(style).ptr() as _, style.len() as _, Seg::copy_of(&Core::facts()).ptr() as _)
            }) as usize);
            if s.address() == 0 { Ex::text(ExKind::IllegalState, &s!("the Rust library refuses this kind of world")).throw(); }
            rt::shared::when_gone(owner, &{
                let s = s.clone();
                fun!(move || {
                    { unsafe { crate::native::hp_world_free(s.ptr() as _) }; }
                })
            });
            return s;
        }
    }
    /// Chunks somebody had changed before there were lairs and before the lizard folk came, which buildings keep away from. bare: nothing is built at all.
    pub fn before(w: &Seg, old: &Set<i64>, older: &Set<i64>, bare: bool) {
        let l: Arr<i32> = Arr::<i32>::new(2 * (old.size() + older.size()));
        let mut n: i32 = 0;
        for s in List::of([old.clone(), older.clone()]).iter() {
            for k in s.iter() {
                l.set(rt::num::inc(&mut n), (k >> 32) as i32);
                l.set(rt::num::inc(&mut n), k as i32);
            }
        }
        {
            unsafe {
                crate::native::hp_world_before(w.ptr() as _, Seg::of(&l).ptr() as _, old.size() as _, older.size() as _, (if bare { 1 } else { 0 }) as _)
            };
        }
    }
    /// What build/facts.rs has to know about blocks.
    pub fn facts() -> Arr<i8> {
        let b: Arr<i8> = Arr::<i8>::new(4 * 256 + 128 + 65536 + 8192 + 64);
        for i in 0..256 {
            b.set(i, Blocks::st().KIND[i]);
            b.set(256 + i, (if Blocks::st().SOLID[i] { 1 } else { 0 }) as i8);
            b.set(512 + i, (if Props::hangs(i) { 1 } else { 0 }) as i8);
            b.set(768 + i, (if Props::is(i) { 1 } else { 0 }) as i8);
        }
        for i in 0..128 { b.set(1024 + i, (if Blocks::st().PANE[i] { 1 } else { 0 }) as i8); }
        for i in 0..65536 {
            b.set(1152 + i, Blocks::shape(i) as i8);
            if Blocks::st().FOP[i] { b.or(66688 + (i >> 3), (1_i32 << (i & 7)) as i8); }
        }
        for q in Den::values().iter() { b.set(74880 + q.ordinal(), (if q.ready() { 1 } else { 0 }) as i8); }
        b
    }
    /// Where a dungeon lies, by the kinds 0 to 2 of Gen.deep, a town for 3, a ruined one for 4, and the deep places of realms, kinds 3 and 4, for 5 and 6.
    /// Numbers.NONE when there is none, null when Java has to work it out.
    pub fn site(s: &Ref<gen_::Shared>, kind: i32, gx: i32, gz: i32) -> Ref<Numbers> {
        {
            let o: Seg = Seg::room_of(rt::seg::DOUBLE, 11);
            let n: i32 = (unsafe { crate::native::hp_site(s.core().ptr() as _, kind as _, gx as _, gz as _, o.ptr() as _) }) as i32;
            if n < 0 {
                Log::info(&cat!("site ", kind, " ", gx, " ", gz, " is found with Java"));
                return Ref::NULL;
            }
            return if n == 0 { Numbers::st().NONE.clone() } else { Numbers::new(&o.to_arr(rt::seg::DOUBLE)) };
        }
    }
    /// Gen.findSpawn, or null when Java has to look.
    pub fn spawn(s: &Ref<gen_::Shared>) -> Arr<f64> {
        {
            let o: Seg = Seg::room_of(rt::seg::DOUBLE, 4);
            if (unsafe {
                crate::native::hp_spawn(s.core().ptr() as _, (if s.style.get() == Lands::NORTH { 1 } else { 0 }) as _, o.ptr() as _)
            }) as i32 != 1 {
                Log::info(&s!("the start is found with Java"));
                return Arr::NULL;
            }
            return o.to_arr(rt::seg::DOUBLE);
        }
    }
    /// What stands in a cell of a world, by the kinds of Gen.FC: NONE when there is nothing, null when Java has to work it out.
    pub fn plan(s: &Ref<gen_::Shared>, t: i32, gx: i32, gz: i32) -> Ref<Plan> {
        {
            let size: Seg = Seg::room_of(rt::seg::INT, 2);
            let at: Seg = Seg::at((unsafe { crate::native::hp_plan(s.core().ptr() as _, t as _, gx as _, gz as _, size.ptr() as _) }) as usize);
            let n: i32 = size.get_nth(rt::seg::INT, 0);
            if n < 0 {
                Log::info(&cat!("landmark ", t, " ", gx, " ", gz, " is planned with Java"));
                return Ref::NULL;
            }
            if n == 0 { return Plan::st().NONE.clone(); }
            let d: Arr<f64> = Arr::<f64>::new(n);
            let v: Arr<i16> = Arr::<i16>::new(size.get_nth(rt::seg::INT, 1));
            let r: Arr<i8> = Arr::<i8>::new(v.len());
            {
                let end = attempt(|| -> Flow<()> {
                    unsafe {
                        crate::native::hp_plan_take(at.ptr() as _, Core::of(&d).ptr() as _, Seg::of(&v).ptr() as _, Core::of_bs(&r).ptr() as _)
                    };
                    #[allow(unreachable_code)] Flow::On
                });
                unsafe { crate::native::hp_plan_free(at.ptr() as _) };
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
            }
            return Plan::new(&Numbers::new(&d), &v, &r);
        }
    }
    /// What using something (act, or -1 for nothing) does to the puzzle of a deep place of realms, see Vault::turn. An empty state is how it stands at first.
    /// Null when there is none.
    pub fn turn(s: &Ref<gen_::Shared>, cell: &Arr<i32>, state: &Arr<i8>, act: i32) -> Ref<Numbers> {
        {
            let q: Seg = Seg::room(rt::names::max(1, state.len()) as i64);
            Seg::copy_in(state, 0, &q, rt::seg::BYTE, 0, state.len());
            {
                let mut room: i32 = 1_i32 << 14;
                loop {
                    let o: Seg = Seg::room_of(rt::seg::DOUBLE, room as i64);
                    let n: i32 = (unsafe {
                        crate::native::hp_turn(s.core().ptr() as _, cell[0] as _, cell[1] as _, cell[2] as _, q.ptr() as _, state.len() as _, act as _,
                            o.ptr() as _, room as _)
                    }) as i32;
                    if n < 0 { return Ref::NULL; }
                    if n <= room {
                        let d: Arr<f64> = Arr::<f64>::new(n);
                        Seg::copy_out(&o, rt::seg::DOUBLE, 0, &d, 0, n);
                        return Numbers::new(&d);
                    }
                    room = n;
                }
            }
        }
    }
    pub fn of_1(a: &Arr<i32>) -> Seg { Seg::of(a) }
    pub fn of_bs(a: &Arr<i8>) -> Seg { Seg::of(a) }
    /// The tables of Blocks, Shapes, Props and Library in Rust. Models and pictures change them while the game starts, so they are handed over again whenever
    /// they differ.
    pub fn rules() -> Ref<Rules> {
        let mut s: i32 = Core::stamp();
        let mut r: Ref<Rules> = Core::st().now.get();
        if !r.is_null() && r.stamp == s { return r; }
        {
            let _in = Core::st().lock_.enter(); s = Core::stamp();
            r = Core::st().now.get();
            if !r.is_null() && r.stamp == s { return r; }
            let n: Arr<f64> = Core::numbers();
            let v: Arr<i8> = Arr::<i8>::new(4 * 65536);
            Blocks::st().KV.copy_to(0, &v, 0, 65536);
            Blocks::solid().copy_to(0, &v, 65536, 65536);
            Blocks::full().copy_to(0, &v, 2 * 65536, 65536);
            for q in 0..65536 { v.set(3 * 65536 + q, Blocks::shape(q) as i8); }
            {
                let at: Seg = Seg::at((unsafe { crate::native::hp_rules(Core::of_bs(&v).ptr() as _, Core::of(&n).ptr() as _, n.len() as _) }) as usize);
                if at.address() == 0 { Ex::text(ExKind::IllegalState, &s!("the Rust library refuses the rules")).throw(); }
                r = Rules::new(&at, s);
                rt::shared::when_gone(&r, &{
                    let at = at.clone();
                    fun!(move || {
                        { unsafe { crate::native::hp_rules_free(at.ptr() as _) }; }
                    })
                });
                return Core::st().now.put(r.clone());
            }
        }
    }
    /// Changes with everything in the tables that is not fixed.
    pub fn stamp() -> i32 {
        let mut h: i32 = (Blocks::solid().ref_id() as i32) * 31 + (Blocks::full().ref_id() as i32);
        h = h * 31 + Blocks::st().FACE.hash_deep();
        h = h * 31 + Blocks::st().MAT.hash_deep();
        h = h * 31 + Blocks::st().SEE.hash_code();
        h = h * 31 + Blocks::st().TINT.hash_code();
        h = h * 31 + Blocks::st().BODY.hash_code();
        h = h * 31 + Blocks::st().EMW.hash_code();
        h = h * 31 + Blocks::st().EMC.hash_code();
        h = h * 31 + Furniture::st().OWN.hash_code();
        (h * 31 + Furniture::st().MASS.hash_code()) * 31 + Library::st().layers.get() * 2 + (if Blocks::st().CUBIC.get() { 1 } else { 0 })
    }
    /// In the order in which rules.rs reads them.
    pub fn numbers() -> Arr<f64> {
        struct All(Vec<f64>);
        impl All {
            fn p(&mut self, v: &[f64]) { self.0.extend_from_slice(v) } fn one(&mut self, v: f64) { self.0.push(v) } fn yes(&mut self,
                b: bool) { self.0.push(if b { 1. } else { 0. }) }
        }
        let mut o = All(Vec::with_capacity(1 << 17)); let ids = Blocks::IDS; let b = Blocks::st();
        for i in 0..ids {
            let f = &b.FACE[i]; if f.is_null() { o.p(&[0.; 5]) } else { o.p(&[1., f[0] as f64, f[1] as f64, f[2] as f64, f[3] as f64]) }
        }
        for i in 0..ids {
            let m = &b.MAT[i]; if m.is_null() { o.p(&[0.; 3]) } else { o.p(&[m[0] as f64, m[1] as f64, m[2] as f64]) }
        }
        for g in b.GLOW.iter() { o.one(g as f64) }
        for c in b.CRYSTAL.iter() {
            if c.is_null() { o.p(&[0.; 5]) } else { o.p(&[1., c[0] as f64, c[1] as f64, c[2] as f64, c[3] as f64]) }
        }
        for a in [&b.ATT, &b.EMW, &b.EMC] { for v in a.iter() { o.one(v as f64) } }
        for c in b.LEAFC.iter() { o.one(c as f64) }
        for v in Furniture::st().OWN.iter() { o.yes(v) }
        for v in Furniture::st().MASS.iter() { o.yes(v) }
        for i in 0..256 { o.yes(Props::hangs(i)) }
        for i in 0..256 { o.one(Props::top(i) as f64) }
        for i in 0..256 {
            if b.KV[i] == Blocks::K_SMOOTH {
                let (m, s) = (&b.MAT[i], &b.SURF[i]); o.p(&[m[0] as f64, m[1] as f64, m[2] as f64, s[0] as f64, s[1] as f64, s[2] as f64, s[3] as f64,
                    b.GLOW[i] as f64])
            } else { o.p(&[0.; 8]) }
        }
        for v in Mesher::st().RULES.iter() { o.one(v as f64) }
        for v in b.SEE.iter() { o.one(v as f64) }
        for v in b.BODY.iter() { o.one(v as f64) }
        for v in b.TINT.iter() { o.one(v as f64) }
        for m in 0..Blocks::LIBS { o.yes(m < Library::PICTURED && Library::st().layers.get() > 0) }
        for s in b.SHAPES.iter() { o.one(s.len() as f64); for q in s.iter() { for x in q.iter() { o.one(x as f64) } } }
        for s in Shapes::st().FACES.iter() {
            o.one(if s.is_null() { 0. } else { s.len() as f64 }); if !s.is_null() {
                for f in s.iter() {
                    o.p(&[f.side as f64, f.lay as f64, f.p.len() as f64]); for k in 0..f.p.len() { for q in [&f.p[k], &f.n[k], &f.t[k]] { o.p(&q.to_vec()) } }
                }
            }
        }
        for i in 0..256 + 16 {
            let q = if i < 256 { if i == Props::SIGN { Ref::NULL } else { Props::of(i) } } else { Props::of(Props::SIGN | (i - 256) << 10) }; o.one(if q.is_null() { -1. } else { q.parts.size() as f64 }); if !q.is_null() {
                for a in q.parts.iter() {
                    o.p(&[a.kind as f64, a.n as f64, a.tex as f64, a.col as f64, a.glow as f64, a.dye as f64,
                        a.p.len() as f64]); for v in a.p.iter() { o.one(v as f64) }
                }
            }
        }
        for c in Props::st().DYE.iter() { o.one(c as f64) }
        let turn = PI * 2.;
        for n in 1..=32 {
            for i in 0..=n {
                let a = i as f64 * turn / n as f64; o.p(&[a.cos(), a.sin()])
            }
        }
        for i in 0..5 {
            let a = (i as f64 + 0.5) * turn / 5.; o.p(&[a.cos(), a.sin()])
        }
        for j in 0..=4 {
            let a = j as f64 * PI / 2. / 4.; o.p(&[a.cos(), a.sin()])
        }
        for i in 0..256 { o.yes(Props::is(i)) }
        let mut kinds: std::collections::HashMap<Vec<u32>, usize> = Default::default(); let mut lists: Vec<Vec<f32>> = vec![]; let mut which = vec![0.; 65536];
        for v in 0..65536 {
            let l: Vec<f32> = Blocks::boxes(v).iter().flat_map(|b| b.to_vec()).collect(); let k = *kinds.entry(l.iter().map(|x| x.to_bits()).collect()).or_insert_with(|| { lists.push(l); lists.len() - 1 }); which[v as usize] = k as f64;
        }
        o.one(lists.len() as f64); for l in &lists { o.one((l.len() / 6) as f64); for x in l { o.one(*x as f64) } }
        o.p(&which); Arr::from_vec(o.0)
    }
    pub fn word(at: i64) -> i32 { Core::st().ALL.get(rt::seg::SHORT, at) as i32 & 0xffff }
    pub fn octet(at: i64) -> i32 { Core::st().ALL.get(rt::seg::BYTE, at) as i32 }
    pub fn bytes(at: i64, n: i64) -> Buf { Seg::at(at as usize).sized(n).as_buf().little() }
    pub fn ints(at: i64, n: i64) -> Ints { if n == 0 { Ints::new(0) } else { Ints::of(&Core::bytes(at, n * 4)) } }
}

/// A list of numbers from Rust, read from the front.
#[derive(Default)]
#[repr(C)]
pub struct Numbers {
    pub a: Fin<Arr<f64>>,
    pub at: Var<i32>,
}
impl rt::Obj for Numbers {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 169, name: "hp.Core$Numbers", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.a, to); }
}
/// What all of `Numbers` share.
#[derive(Default)]
pub struct NumbersStatics { pub NONE: Fin<Ref<Numbers>>, }
static NUMBERS_STATICS: rt::shared::Statics<NumbersStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Numbers {
    #[inline]
    pub fn st() -> &'static NumbersStatics { NUMBERS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static NumbersStatics) { Fin::init(&st.NONE, Numbers::new(&Arr::<f64>::new(0))); }
    pub fn new(a: &Arr<f64>) -> Ref<Numbers> {
        let it = Ref::<Numbers>::alloc(); it.construct(a); it
    }
    pub fn construct(&self, a: &Arr<f64>) { Fin::init(&self.a, a.clone()); }
    pub fn d(&self) -> f64 { self.a[self.at.inc()] }
    pub fn i(&self) -> i32 { self.a[self.at.inc()] as i32 }
    pub fn set_i(&self, n: i32) -> Arr<i32> {
        let o: Arr<i32> = Arr::<i32>::new(n);
        for k in 0..n { o.set(k, self.i()); }
        o
    }
    pub fn set_d(&self, n: i32) -> Arr<f64> {
        self.at.add(n);
        self.a.copy_of_range(self.at.get() - n, self.at.get())
    }
    /// A place and the side it looks to, or null.
    pub fn mark(&self) -> Arr<i32> {
        let there: bool = self.i() != 0;
        let p: Arr<i32> = self.set_i(4);
        if there { p.clone() } else { Arr::NULL }
    }
    pub fn text(&self) -> Str {
        let c: Arr<u16> = Arr::<u16>::new(self.i());
        for k in 0..c.len() { c.set(k, self.i() as u16); }
        Str::chars(&c)
    }
    pub fn seat(&self) -> Arr<f64> {
        let there: bool = self.i() != 0;
        let p: Arr<f64> = self.set_d(4);
        if there { p.clone() } else { Arr::NULL }
    }
    /// A place, or null.
    pub fn place(&self) -> Arr<i32> {
        let there: bool = self.i() != 0;
        let p: Arr<i32> = self.set_i(3);
        if there { p.clone() } else { Arr::NULL }
    }
    pub fn done(&self) -> bool { self.at.get() == self.a.len() }
}

/// What a plan is made from: its numbers and its box of voxels.
#[derive(Default)]
#[repr(C)]
pub struct Plan {
    pub n: Ref<Numbers>,
    pub v: Arr<i16>,
    pub r: Arr<i8>,
}
impl rt::Obj for Plan {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 170, name: "hp.Core$Plan", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.n, to);
        rt::cycles::see(&self.v, to);
        rt::cycles::see(&self.r, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.n, &o.n) && rt::Key::same(&self.v, &o.v) && rt::Key::same(&self.r, &o.r))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.n)), rt::Key::hash(&self.v)), rt::Key::hash(&self.r)))
    }
}
/// What all of `Plan` share.
#[derive(Default)]
pub struct PlanStatics { pub NONE: Fin<Ref<Plan>>, }
static PLAN_STATICS: rt::shared::Statics<PlanStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Plan {
    #[inline]
    pub fn st() -> &'static PlanStatics { PLAN_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PlanStatics) { Fin::init(&st.NONE, Plan::new(&Ref::NULL, &Arr::NULL, &Arr::NULL)); }
    pub fn new(n: &Ref<Numbers>, v: &Arr<i16>, r: &Arr<i8>) -> Ref<Plan> { Ref::new(Plan { n: n.clone(), v: v.clone(), r: r.clone() }) }
}

/// One thread's chunk while it is being filled.
#[derive(Default)]
#[repr(C)]
pub struct Filler {
    pub at: Fin<Seg>,
    pub counts: Fin<Seg>,
}
impl rt::Obj for Filler {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 171, name: "hp.Core$Filler", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.counts, to);
    }
}
#[allow(dead_code)]
impl Filler {
    pub fn new() -> Ref<Filler> {
        let it = Ref::<Filler>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.counts, Seg::room_of(rt::seg::INT, 2));
        {
            let a: Seg = { Fin::init(&self.at, Seg::at((unsafe { crate::native::hp_chunk() }) as usize)); self.at.clone() };
            rt::shared::when_gone(&me(self), &{
                let a = a.clone();
                fun!(move || {
                    { unsafe { crate::native::hp_chunk_free(a.ptr() as _) }; }
                })
            });
        }
    }
    /// Fills a chunk with everything. False when Java has to do it.
    pub fn fill(&self, s: &Ref<gen_::Shared>, c: &Ref<Chunk>) -> bool {
        let r: Ref<Rules> = Core::rules();
        {
            if (unsafe {
                crate::native::hp_chunk_fill(self.at.ptr() as _, s.core().ptr() as _, r.at.ptr() as _, c.cx.get() as _, c.cz.get() as _,
                    (if Blocks::st().CUBIC.get() { 1 } else { 0 }) as _, self.counts.ptr() as _)
            }) as i32 != 1 { return Filler::refused(c); }
            let f: Arr<f32> = Arr::<f32>::new(self.counts.get_nth(rt::seg::INT, 0) * Chunk::FALL);
            let who: Arr<i32> = Arr::<i32>::new(self.counts.get_nth(rt::seg::INT, 1) * Chunk::FOLK);
            unsafe {
                crate::native::hp_chunk_blocks(self.at.ptr() as _, Seg::of(&c.T.get()).ptr() as _, Core::of_bs(&c.D.get()).ptr() as _,
                    Core::of_1(&who).ptr() as _)
            };
            unsafe {
                crate::native::hp_chunk_columns(self.at.ptr() as _, Core::of_bs(&c.tint).ptr() as _, Core::of_bs(&c.map).ptr() as _,
                    Core::of_bs(&c.bio).ptr() as _, Seg::of(&c.level).ptr() as _, Core::of_bs(&c.flow_x).ptr() as _, Core::of_bs(&c.flow_z).ptr() as _,
                    Core::of_bs(&c.foam).ptr() as _, Seg::of(&f).ptr() as _)
            };
            c.falls.set(f.clone());
            if who.len() > 0 { c.npcs.set(who.clone()); }
            return true;
        }
    }
    pub fn refused(c: &Ref<Chunk>) -> bool {
        Log::info(&cat!("chunk ", c.cx.get(), " ", c.cz.get(), " is filled with Java"));
        c.T.get().fill(0_i16);
        false
    }
}

/// One thread's room for asking about places. The calls may take long, so they work on memory of their own and nobody waits for them.
#[derive(Default)]
#[repr(C)]
pub struct Room {
    pub places: Var<Arr<f64>>,
    pub found: Var<Arr<f64>>,
    pub at: Var<Seg>,
}
impl rt::Obj for Room {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 172, name: "hp.Core$Room", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.places, to);
        rt::cycles::see(&self.found, to);
        rt::cycles::see(&self.at, to);
    }
}
#[allow(dead_code)]
impl Room {
    pub fn new() -> Ref<Room> {
        let it = Ref::<Room>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.places.set(Arr::<f64>::new(0));
        self.found.set(Arr::<f64>::new(0));
        self.at.set(Seg::NULL);
    }
    /// Fills found for the first n of the places (x and z). False when Java has to do it.
    pub fn columns(&self, s: &Ref<gen_::Shared>, n: i32, water: bool) -> bool {
        let to: i64 = n as i64 * 16;
        let size: i64 = to + (n * Core::COLUMN) as i64 * 8;
        if self.at.peek().byte_size() < size { self.at.set(Seg::room(size + size / 4)); }
        if self.found.peek().len() < n * Core::COLUMN { self.found.set(Arr::<f64>::new(n * Core::COLUMN)); }
        Seg::copy_in(&self.places.get(), 0, &self.at.get(), rt::seg::DOUBLE, 0, n * 2);
        {
            if (unsafe {
                crate::native::hp_columns(s.core().ptr() as _, self.at.get().ptr() as _, n as _, (if water { 1 } else { 0 }) as _,
                    self.at.peek().after(to).ptr() as _)
            }) as i32 != 1 {
                Log::info(&cat!("land at ", self.places.peek()[0], " ", self.places.peek()[1], " is worked out with Java"));
                return false;
            }
        }
        Seg::copy_out(&self.at.get(), rt::seg::DOUBLE, to, &self.found.get(), 0, n * Core::COLUMN);
        true
    }
    /// Chunk.falls without those of the isles, or null when Java has to do it.
    pub fn falls(&self, s: &Ref<gen_::Shared>, x0: i32, z0: i32) -> Arr<f32> {
        {
            let mut most: i32 = 16;
            loop {
                'c1: {
                    if self.at.peek().byte_size() < most as i64 * 32 { self.at.set(Seg::room(most as i64 * 32)); }
                    let mut n: i32 = Default::default();
                    {
                        n = (unsafe { crate::native::hp_falls(s.core().ptr() as _, x0 as _, z0 as _, self.at.get().ptr() as _, most as _) }) as i32;
                    }
                    if n < 0 { return Arr::NULL; }
                    if n > most {
                        most = n;
                        break 'c1;
                    }
                    let f: Arr<f32> = Arr::<f32>::new(n * Chunk::FALL);
                    Seg::copy_out(&self.at.get(), rt::seg::FLOAT, 0, &f, 0, f.len());
                    return f;
                }
            }
        }
    }
}

// ------------------------------------------------------------ meshes
/// What blocks look like, as Rust keeps it.
#[derive(Default)]
#[repr(C)]
pub struct Rules {
    pub at: Seg,
    pub stamp: i32,
}
impl rt::Obj for Rules {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 173, name: "hp.Core$Rules", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.at, to); }
}
#[allow(dead_code)]
impl Rules {
    pub fn new(at: &Seg, stamp: i32) -> Ref<Rules> { Ref::new(Rules { at: at.clone(), stamp }) }
}

/// Builds meshes for one thread at a time, see Mesher.mesh. Its memory goes when nobody holds it any more.
#[derive(Default)]
#[repr(C)]
pub struct Builder {
    pub at: Fin<Seg>,
    pub size: Fin<Arr<i32>>,
}
impl rt::Obj for Builder {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 175, name: "hp.Core$Builder", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.size, to);
    }
}
#[allow(dead_code)]
impl Builder {
    pub fn new() -> Ref<Builder> {
        let it = Ref::<Builder>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.size, Arr::<i32>::new(16));
        {
            let a: Seg = { Fin::init(&self.at, Seg::at((unsafe { crate::native::hp_mesher() }) as usize)); self.at.clone() };
            rt::shared::when_gone(&me(self), &{
                let a = a.clone();
                fun!(move || {
                    { unsafe { crate::native::hp_mesher_free(a.ptr() as _) }; }
                })
            });
        }
    }
    /// The mesh of ck[4], or null when Java has to do it.
    pub fn mesh(&self, ck: &Arr<Ref<Chunk>>, n: &Ref<Noise>, deep: bool) -> Ref<MeshData> {
        let me: Ref<Chunk> = ck[4].clone();
        let r: Ref<Rules> = Core::rules();
        {
            let f: Arr<f32> = me.falls.get();
            unsafe {
                crate::native::hp_mesh_start(self.at.ptr() as _, Core::of_bs(&me.bio).ptr() as _, Seg::of(&f).ptr() as _, f.len() as _)
            };
            let b: Arr<Arr<i16>> = Arr::<Arr<i16>>::new(9);
            for k in 0..9 {
                b.set(k, ck[k].t());
                unsafe {
                    crate::native::hp_mesh_cover(self.at.ptr() as _, Seg::of(&b[k].clone()).ptr() as _, Seg::of(&ck[k].level).ptr() as _)
                };
            }
            for k in 0..9 {
                let c: Ref<Chunk> = ck[k].clone();
                if (unsafe {
                    crate::native::hp_mesh_tile(self.at.ptr() as _, k as _, Seg::of(&b[k].clone()).ptr() as _, Core::of_bs(&c.d()).ptr() as _,
                        Core::of_bs(&c.tint).ptr() as _, Seg::of(&c.level).ptr() as _, Core::of_bs(&c.flow_x).ptr() as _, Core::of_bs(&c.flow_z).ptr() as _,
                        Core::of_bs(&c.foam).ptr() as _)
                }) as i32 != 1 { return Ref::NULL; }
            }
            if (unsafe {
                crate::native::hp_mesh(self.at.ptr() as _, r.at.ptr() as _, n.core().ptr() as _, me.cx.get() as _, me.cz.get() as _,
                    (if Blocks::st().CUBIC.get() { 1 } else { 0 }) as _, (if deep { 1 } else { 0 }) as _)
            }) as i32 != 1 { return Ref::NULL; }
            return self.taken(true);
        }
    }
    /// A tile of distant land, or null when Java has to do it. See Mesher.lod.
    pub fn far(&self, g: &Ref<Gen>, x0: i32, z0: i32, step: i32, n: i32, trees: bool) -> Ref<MeshData> {
        let r: Ref<Rules> = Core::rules();
        {
            if (unsafe {
                crate::native::hp_far(self.at.ptr() as _, g.S.core().ptr() as _, r.at.ptr() as _, x0 as _, z0 as _, step as _, n as _,
                    (if trees { 1 } else { 0 }) as _)
            }) as i32 == 1 { return self.taken(false); }
            Log::info(&cat!("far land at ", x0, " ", z0, " is built with Java"));
            return Ref::NULL;
        }
    }
    /// The mesh that Rust has just finished.
    pub fn taken(&self, light: bool) -> Ref<MeshData> {
        let s: Arr<i32> = self.size.clone();
        unsafe { crate::native::hp_mesh_sizes(self.at.ptr() as _, Core::of_1(&s).ptr() as _) };
        let m: Ref<MeshData> = MeshData::new();
        m.v.set(Arr::<i32>::new(s[0]));
        m.i.set(Arr::<i32>::new(s[1]));
        m.g.set(Arr::<i32>::new(s[4]));
        m.l.set(Arr::<i32>::new(s[5]));
        if light { m.light.set(Arr::<i16>::new(Blocks::VOX)); }
        let d: Ref<MeshData> = MeshData::new();
        d.v.set(Arr::<i32>::new(s[2]));
        d.i.set(Arr::<i32>::new(s[3]));
        let glow: Seg = if light { Seg::of(&m.light.get()) } else { Seg::NULL };
        unsafe {
            crate::native::hp_mesh_take(self.at.ptr() as _, Core::of_1(m.v.peek()).ptr() as _, Core::of_1(m.i.peek()).ptr() as _,
                Core::of_1(d.v.peek()).ptr() as _, Core::of_1(d.i.peek()).ptr() as _, Core::of_1(m.g.peek()).ptr() as _, Core::of_1(m.l.peek()).ptr() as _,
                glow.ptr() as _)
        };
        let ys: f32 = MeshWriter::YS as f32;
        m.nv.set(s[0] / 7);
        m.n_solid.set(s[6]);
        m.n_cut.set(s[7]);
        m.n_water.set(s[8]);
        m.glass.set(s[9]);
        m.wet_glass.set(s[10]);
        m.ng.set(s[4] / 4);
        m.nl.set(s[5] / 5);
        m.y0.set(s[11] as f32 / ys);
        m.y1.set(s[12] as f32 / ys);
        if s[15] >= 0 { m.y1.set(rt::names::max(m.y1.get(), s[15] as f32 / ys + 1.5)); }
        m.y0.set(min(m.y0.get(), m.y1.get()));
        m.y1.add(1.);
        if d.v.peek().len() > 0 {
            d.nv.set(s[2] / 7);
            d.n_solid.set(s[3]);
            d.dark.set(true);
            d.g.set(d.l.put(Arr::<i32>::new(0)));
            d.y0.set(s[13] as f32 / ys);
            d.y1.set(s[14] as f32 / ys + 1.);
            m.deep.set(d.clone());
        }
        m
    }
}

/// The chunks around the player as Rust makes and keeps them, see stream.rs. Only the main thread may use it, get apart.
#[derive(Default)]
#[repr(C)]
pub struct Stream {
    pub at: Fin<Seg>,
    pub shown: Var<Ref<Rules>>,
    pub cubic: Var<bool>,
    pub opened: Var<bool>,
    pub four: Fin<Arr<i64>>,
    pub mesh: Fin<Arr<i64>>,
    pub five: Fin<Arr<i32>>,
}
impl rt::Obj for Stream {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 176, name: "hp.Core$Stream", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.shown, to);
        rt::cycles::see(&self.four, to);
        rt::cycles::see(&self.mesh, to);
        rt::cycles::see(&self.five, to);
    }
}
#[allow(dead_code)]
impl Stream {
    pub fn new(threads: i32) -> Ref<Stream> {
        let it = Ref::<Stream>::alloc(); it.construct(threads); it
    }
    pub fn construct(&self, threads: i32) {
        Fin::init(&self.four, Arr::<i64>::new(4));
        Fin::init(&self.mesh, Arr::<i64>::new(23));
        Fin::init(&self.five, Arr::<i32>::new(5));
        {
            let a: Seg = {
                Fin::init(&self.at, Seg::at((unsafe { crate::native::hp_stream(threads as _) }) as usize)); self.at.clone()
            };
            rt::shared::when_gone(&me(self), &{
                let a = a.clone();
                fun!(move || {
                    { unsafe { crate::native::hp_stream_free(a.ptr() as _) }; }
                })
            });
        }
    }
    pub fn hold(&self) { (); }
    /// Before anything is made: which world it is, and what blocks look like now.
    pub fn ready(&self, s: &Ref<gen_::Shared>) {
        let r: Ref<Rules> = Core::rules();
        {
            if r != self.shown.get() || self.cubic.get() != Blocks::st().CUBIC.get() {
                unsafe {
                    crate::native::hp_stream_look(self.at.ptr() as _, r.at.ptr() as _, (if Blocks::st().CUBIC.get() { 1 } else { 0 }) as _)
                };
                self.shown.set(r.clone());
                self.cubic.set(Blocks::st().CUBIC.get());
            }
            if !self.opened.get() {
                unsafe { crate::native::hp_stream_open(self.at.ptr() as _, s.core().ptr() as _) };
                self.opened.set(true);
            }
        }
    }
    pub fn close(&self) {
        { unsafe { crate::native::hp_stream_close(self.at.ptr() as _) }; }
    }
    /// Any thread: voxel | density << 16, or -1 where there is no chunk.
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        {
            return (unsafe { crate::native::hp_stream_get(self.at.ptr() as _, x as _, y as _, z as _) }) as i32;
        }
    }
    // any thread; what blocks look like has to be known, see ready
    /// Moves a body, see creature.rs.
    pub fn move_(&self, m: i64, dt: f64, gravity: f64, terminal: f64) -> bool {
        {
            return (unsafe { crate::native::hp_move(self.at.ptr() as _, m as _, dt as _, gravity as _, terminal as _) }) as i32 == 1;
        }
    }
    pub fn limp(&self, joints: &Arr<f64>, rods: &Arr<f64>, steps: i32, out: &Arr<f64>) -> bool {
        {
            return (unsafe {
                crate::native::hp_limp(self.at.ptr() as _, Seg::of(joints).ptr() as _, (joints.len() / 7) as _, Seg::of(rods).ptr() as _,
                    (rods.len() / 4) as _, steps as _, Seg::of(out).ptr() as _)
            }) as i32 == 1;
        }
    }
    /// One of the things Rust does for a creature, see Minds: 0 when Java has to do it.
    pub fn think(&self, what: i32, who: i64, scene: i64) -> i32 {
        {
            return match what {
                Core::GO => { (unsafe { crate::native::hp_go(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                Core::SWUM => { (unsafe { crate::native::hp_swum(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                Core::MIND => { (unsafe { crate::native::hp_mind(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                Core::ROAM => { (unsafe { crate::native::hp_roam(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                Core::DUEL => { (unsafe { crate::native::hp_duel(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                Core::WOUND => { (unsafe { crate::native::hp_wound(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                Core::HIT => { (unsafe { crate::native::hp_strike(self.at.ptr() as _, who as _, scene as _) }) as i32 }
                _ => { (unsafe { crate::native::hp_ails(self.at.ptr() as _, who as _, scene as _) }) as i32 }
            };
        }
    }
    pub fn sees(&self, who: i64, whom: i64, r: f64) -> i32 {
        { return (unsafe { crate::native::hp_sees(self.at.ptr() as _, who as _, whom as _, r as _) }) as i32; }
    }
    /// See items.rs.
    pub fn items(&self, scene: i64, from: i32, phase: i32, reach: f64) -> i32 {
        {
            return (unsafe { crate::native::hp_items(self.at.ptr() as _, scene as _, from as _, phase as _, reach as _) }) as i32;
        }
    }
    /// 1 when it hits, 0 when not, -1 when Java has to look.
    pub fn ray(&self, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64, max: f64, plants: bool, out: &Arr<f64>) -> i32 {
        {
            return (unsafe {
                crate::native::hp_ray(self.at.ptr() as _, ox as _, oy as _, oz as _, dx as _, dy as _, dz as _, max as _, (if plants { 1 } else { 0 }) as _,
                    Seg::of(out).ptr() as _)
            }) as i32;
        }
    }
    /// x y z of each cell of a way; empty when there is none, null when Java has to look.
    pub fn route(&self, ends: &Arr<f64>, gates: &Arr<i32>) -> Arr<f64> {
        let o: Arr<f64> = Arr::<f64>::new(3 * 16384);
        {
            let n: i32 = (unsafe {
                crate::native::hp_route(self.at.ptr() as _, Seg::of(ends).ptr() as _, Core::of_1(gates).ptr() as _, (gates.len() / 3) as _,
                    Seg::of(&o).ptr() as _, (o.len() / 3) as _)
            }) as i32;
            return if n < 0 { Arr::NULL } else { o.copy_of(n * 3) };
        }
    }
    /// Asks where the cells of a chunk are. False when it is gone.
    pub fn cells(&self, c: &Ref<Chunk>) -> bool {
        {
            if (unsafe {
                crate::native::hp_stream_cells(self.at.ptr() as _, c.cx.get() as _, c.cz.get() as _, Seg::of(&self.four).ptr() as _)
            }) as i32 != 1 { return false; }
            c.t_at.set(self.four[0]);
            c.d_at.set(self.four[1]);
            c.light_at.set(self.four[2]);
            return true;
        }
    }
    /// Everything about a new chunk but its cells.
    pub fn chunk(&self, cx: i32, cz: i32) -> Ref<Chunk> {
        let c: Ref<Chunk> = Chunk::new_3(cx, cz, &me(self));
        let f: Arr<f32> = Arr::<f32>::new(64 * Chunk::FALL);
        let n: Arr<i32> = Arr::<i32>::new(1);
        {
            let people: i32 = (unsafe {
                crate::native::hp_stream_land(self.at.ptr() as _, cx as _, cz as _, Core::of_bs(&c.tint).ptr() as _, Core::of_bs(&c.map).ptr() as _,
                    Core::of_bs(&c.bio).ptr() as _, Seg::of(&c.level).ptr() as _, Core::of_bs(&c.flow_x).ptr() as _, Core::of_bs(&c.flow_z).ptr() as _,
                    Core::of_bs(&c.foam).ptr() as _, Seg::of(&f).ptr() as _, Core::of_1(&n).ptr() as _)
            }) as i32;
            if people < 0 { return Ref::NULL; }
            if n[0] > 0 { c.falls.set(f.copy_of(n[0] * Chunk::FALL)); }
            c.npcs.set(self.list(people));
            c.state.set(Chunk::READY);
            return c;
        }
    }
    /// Hands in a chunk that Java had to make.
    pub fn give(&self, c: &Ref<Chunk>) {
        {
            unsafe {
                crate::native::hp_stream_give(self.at.ptr() as _, c.cx.get() as _, c.cz.get() as _, Seg::of(&c.T.get()).ptr() as _,
                    Core::of_bs(&c.D.get()).ptr() as _, Core::of_bs(&c.tint).ptr() as _, Core::of_bs(&c.map).ptr() as _, Core::of_bs(&c.bio).ptr() as _,
                    Seg::of(&c.level).ptr() as _, Core::of_bs(&c.flow_x).ptr() as _, Core::of_bs(&c.flow_z).ptr() as _, Core::of_bs(&c.foam).ptr() as _,
                    Seg::of(&c.falls.get()).ptr() as _, (c.falls.peek().len() / Chunk::FALL) as _, Core::of_1(c.npcs.peek()).ptr() as _,
                    (c.npcs.peek().len() / Chunk::FOLK) as _)
            };
        }
    }
    pub fn list(&self, n: i32) -> Arr<i32> {
        let l: Arr<i32> = Arr::<i32>::new(n);
        if n > 0 { unsafe { crate::native::hp_stream_list(self.at.ptr() as _, Core::of_1(&l).ptr() as _) }; }
        l
    }
    // each of these gives the events that are waiting, or null
    pub fn waiting(&self, n: i32) -> Arr<i32> {
        if n == 0 { return Arr::NULL; }
        let e: Arr<i32> = Arr::<i32>::new(n);
        unsafe { crate::native::hp_stream_events(self.at.ptr() as _, Core::of_1(&e).ptr() as _, n as _) };
        e
    }
    pub fn set(&self, x: i32, y: i32, z: i32, v: i32, density: i32) -> Arr<i32> {
        {
            return self.waiting((unsafe { crate::native::hp_stream_set(self.at.ptr() as _, x as _, y as _, z as _, v as _, density as _) }) as i32);
        }
    }
    pub fn group(&self, on: bool) -> Arr<i32> {
        {
            return self.waiting((unsafe { crate::native::hp_stream_group(self.at.ptr() as _, (if on { 1 } else { 0 }) as _) }) as i32);
        }
    }
    pub fn update(&self, x: f64, z: f64, view: i32) -> Arr<i32> {
        {
            return self.waiting((unsafe { crate::native::hp_stream_update(self.at.ptr() as _, x as _, z as _, view as _) }) as i32);
        }
    }
    pub fn plan(&self, x: f64, z: f64, far: i32, horizon: i32) -> Arr<i32> {
        {
            return self.waiting((unsafe { crate::native::hp_stream_plan(self.at.ptr() as _, x as _, z as _, far as _, horizon as _) }) as i32);
        }
    }
    pub fn taken(&self, id: i32, low: i32) -> Arr<i32> {
        {
            return self.waiting((unsafe { crate::native::hp_stream_taken(self.at.ptr() as _, id as _, low as _) }) as i32);
        }
    }
    pub fn next(&self) -> Ref<Next> {
        {
            let kind: i32 = (unsafe { crate::native::hp_stream_next(self.at.ptr() as _, Seg::of(&self.mesh).ptr() as _) }) as i32;
            if kind == 0 { return Ref::NULL; }
            let o: Arr<i64> = self.mesh.clone();
            let m: Ref<MeshData> = Stream::part(&o, 2, 10, 12, 19);
            m.n_solid.set(o[14] as i32);
            m.n_cut.set(o[15] as i32);
            m.n_water.set(o[16] as i32);
            m.glass.set(o[17] as i32);
            m.wet_glass.set(o[18] as i32);
            if o[7] > 0 {
                let d: Ref<MeshData> = m.deep.put(Stream::part(&o, 6, -1, -1, 21));
                d.n_solid.set(o[9] as i32);
                d.dark.set(true);
            }
            return Next::new(kind - 1, o[0] as i32, o[1] as i32, &m);
        }
    }
    pub fn part(o: &Arr<i64>, v: i32, g: i32, l: i32, y: i32) -> Ref<MeshData> {
        let m: Ref<MeshData> = MeshData::new();
        m.raw.set(arr![Core::ints(o[v], o[v + 1]), Core::ints(o[v + 2], o[v + 3]), if g < 0 { Core::ints(0, 0) } else { Core::ints(o[g], o[g + 1]) },
            if l < 0 { Core::ints(0, 0) } else { Core::ints(o[l], o[l + 1]) }]);
        m.nv.set(m.raw.peek()[0].capacity() / 7);
        m.ng.set(m.raw.peek()[2].capacity() / 4);
        m.nl.set(m.raw.peek()[3].capacity() / 5);
        m.y0.set(f32::from_bits(o[y] as i32 as u32));
        m.y1.set(f32::from_bits(o[y + 1] as i32 as u32));
        m
    }
    pub fn ask(&self, what: i32) -> Arr<i32> {
        { return self.list((unsafe { crate::native::hp_stream_ask(self.at.ptr() as _, what as _) }) as i32); }
    }
    /// Of the chunk that was taken last.
    pub fn lights(&self) -> Arr<i32> { self.ask(0) }
    pub fn pieces(&self) -> Arr<i32> {
        let p: Arr<i32> = self.ask(1);
        if p.len() == 0 { Arr::NULL } else { p.clone() }
    }
    pub fn changed(&self) -> Set<i64> {
        let l: Arr<i32> = self.ask(3);
        let s: Set<i64> = Set::new();
        for i in (0..l.len()).step_by(2) { s.add(Chunk::key(l[i], l[i + 1])); }
        s
    }
    pub fn changes(&self) -> Map<i64, Map<i32, i32>> {
        let l: Arr<i32> = self.ask(2);
        let m: Map<i64, Map<i32, i32>> = Map::new();
        {
            let mut i: i32 = 0;
            while i < l.len() {
                let e: Map<i32, i32> = Map::new();
                m.put_quiet(Chunk::key(l[i], l[i + 1]), e.clone());
                let mut n: i32 = l[i + 2];
                i += 3;
                {
                    while n > 0 {
                        e.put_quiet(l[i], l[i + 1]);
                        n -= 1;
                        i += 2;
                    }
                }
            }
        }
        m
    }
    pub fn again(&self) {
        { unsafe { crate::native::hp_stream_again(self.at.ptr() as _) }; }
    }
    /// Meshed chunks, all chunks, and when asked for all: 1 when nothing is left to do, packed chunks, their mean size.
    pub fn counts(&self, all: bool) -> Arr<i32> {
        {
            unsafe {
                crate::native::hp_stream_counts(self.at.ptr() as _, Core::of_1(&self.five).ptr() as _, (if all { 1 } else { 0 }) as _)
            };
            return self.five.clone();
        }
    }
    /// Whether blocks of the material library are among the changes.
    pub fn save(&self, f: &Path, seed: i32) -> bool { self.file(crate::native::hp_stream_save, f, seed) != 0 }
    /// Both ways between the world and its file; what went wrong is thrown in the words of the simulation.
    fn file(&self, way: unsafe extern "C" fn(*mut crate::native::Handle, *const u8, i32, i32, *mut i32) -> i32, f: &Path, seed: i32) -> i32 {
        let p = f.to_absolute_path().to_str(); let mut n = 0; let r = unsafe { way(self.at.ptr() as _, p.as_str().as_ptr(), p.as_str().len() as i32, seed,
            &mut n) };
        if r < 0 {
            let why: Vec<u8> = self.list(n).iter().map(|b| b as u8).collect(); rt::fail(ExKind::Io, &String::from_utf8_lossy(&why))
        }
        r
    }
    pub fn load(&self, f: &Path, seed: i32) { self.file(crate::native::hp_stream_load, f, seed); }
}

/// The next mesh: level of detail and where it is. It lasts until taken is called.
#[derive(Default)]
#[repr(C)]
pub struct Next {
    pub lod: i32,
    pub x: i32,
    pub z: i32,
    pub m: Ref<MeshData>,
}
impl rt::Obj for Next {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 177, name: "hp.Core$Stream$Next", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.m, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.lod, &o.lod) && rt::Key::same(&self.x, &o.x) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.m, &o.m))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.lod)), rt::Key::hash(&self.x)), rt::Key::hash(&self.z)),
            rt::Key::hash(&self.m)))
    }
}
#[allow(dead_code)]
impl Next {
    pub fn new(lod: i32, x: i32, z: i32, m: &Ref<MeshData>) -> Ref<Next> { Ref::new(Next { lod, x, z, m: m.clone() }) }
}

