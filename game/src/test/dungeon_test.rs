#[allow(unused_imports)]
use crate::prelude::*;

/// Plans dungeons in every kind of world and walks through them: DungeonTest [seed] [cells across]. -Dstyle=0..4 picks one world.
#[derive(Default)]
#[repr(C)]
pub struct DungeonTest {}
impl rt::Obj for DungeonTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 450, name: "hp.DungeonTest", above: &[] };
}
#[allow(dead_code)]
impl DungeonTest {
    pub fn new() -> Ref<DungeonTest> {
        let it = Ref::<DungeonTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let n: i32 = if a.len() > 1 { parse_int(&a[1].clone()) } else { 8 };
        let only: i32 = rt::text::setting_int(&s!("style"), -1);
        let bad: i32 = List::of_arr(&Lands::values()).filter(|&l: &Lands| only < 0 || l.ordinal() == only).parallel().map(|&l: &Lands| DungeonTest::world(seed,
            l, n)).sum();
        println!("{}", &cat!(bad, " problems"));
        if bad > 0 { std::process::exit(1); }
    }
    pub fn world(seed: i32, land: Lands, n: i32) -> i32 {
        let g: Ref<Gen> = Gen::new(&gen_::Shared::new_2(seed, land));
        let mut towns: i32 = 0;
        let mut lairs: i32 = 0;
        let mut wild: i32 = 0;
        let mut bad: i32 = 0;
        let mut rooms: i32 = 0;
        let mut people: i32 = 0;
        let types: Arr<i32> = Arr::<i32>::new(dungeon::Type::values().len());
        let mut slow: f64 = 0.;
        let mut all: f64 = 0.;
        let o: Text = Text::new();
        let l: List<Ref<dungeon::Site>> = List::new();
        for j in -n / 2..n / 2 {
            for i in -n / 2..n / 2 {
                if !g.site(i, j).is_null() {
                    towns += 1;
                    let s: Ref<dungeon::Site> = g.deep(0, i, j);
                    if !s.is_null() {
                        lairs += 1;
                        l.add(s.clone());
                    }
                }
                let s: Ref<dungeon::Site> = g.deep(1, i, j);
                if !s.is_null() {
                    wild += 1;
                    l.add(s.clone());
                }
            }
        }
        let first: i32 = l.size();
        let span: i32 = n * Dungeon::CELL / Dungeon::CAVES;
        for j in -span / 2..span / 2 {
            for i in -span / 2..span / 2 {
                let s: Ref<dungeon::Site> = g.deep(2, i, j);
                if !s.is_null() { l.add(s.clone()); }
            }
        }
        let below: i32 = l.size() - first;
        let mut over: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < l.size() {
                {
                    let mut k: i32 = i + 1;
                    while k < l.size() {
                        if hypot((l.at(i).x.get() - l.at(k).x.get()) as f64, (l.at(i).z.get() - l.at(k).z.get()) as f64) < 120. { over += 1; }
                        k += 1;
                    }
                }
                i += 1;
            }
        }
        for s in l.look() {
            let t: i64 = nano_time();
            let mut d: Ref<Dungeon> = Default::default();
            {
                let end = attempt(|| -> Flow<()> {
                    d = Dungeon::new(&g, s, &gen_::Feature::new());
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Runtime) => {
                        bad += 1;
                        o.append(&cat!("    ", s.type_.get(), " ", s.x.get(), " ", s.z.get(), ": ", e, "\n"));
                        continue;
                    }
                    Err(e) => e.throw(),
                }
            }
            let ms: f64 = (nano_time() - t) as f64 / 1e6;
            slow = max(slow, ms);
            all += ms;
            types.add(s.type_.get().ordinal(), 1);
            rooms += d.rooms.size();
            people += d.dwellers.size();
            let p: Str = DungeonTest::check(&d);
            if !p.is_null() {
                bad += 1;
                o.append(&cat!("    ", s.type_.get(), " at ", s.x.get(), " ", s.z.get(), ": ", p, "\n"));
            }
        }
        print!("{}", say!(&s!("%s: %d towns, %d with a lair, %d wild places, %d under caves, %.1f rooms and %.1f dwellers each, %s, %d too close, plan %.0f ms, slowest %.0f ms, %d problems%n%s"), land.title, towns, lairs, wild, below, rooms as f64 / l.size() as f64, people as f64 / l.size() as f64, DungeonTest::kinds(&types), over, all / l.size() as f64, slow, bad, if o.len() > 700 { Any::of(cat!(o.to_str().substring_to(0, 700), "...\n")) } else { Any::of(o.to_str()) }));
        bad
    }
    pub fn kinds(n: &Arr<i32>) -> Str {
        let b: Text = Text::new();
        for t in dungeon::Type::values().iter() {
            b.append(&(if b.len() > 0 { s!(" ") } else { s!("") })).append(&t.name().to_lower_case()).append(&(' ' as u16)).append(&n[t.ordinal()]);
        }
        b.to_str()
    }
    pub fn near(s: &Set<i64>, p: &Arr<i32>) -> bool {
        for y in -1..=1 {
            for z in -2..=2 {
                for x in -2..=2 {
                    if s.contains(&Game::key(p[0] + x, p[1] + y, p[2] + z)) { return true; }
                }
            }
        }
        false
    }
    /// What is wrong with it, or null.
    pub fn check(d: &Ref<Dungeon>) -> Str {
        let top: i32 = d.site.y.get() + 1;
        if d.start().is_null() {
            let b: Text = Text::of(&cat!("no way in, top ", top, " first floor ", d.rooms.at(0).y.get(), ":"));
            for y in (top - 14 + 1..=top + 5).rev() {
                let i: i32 = d.vol.at(d.site.x.get(), y, d.site.z.get());
                b.append(&s!(" ")).append(&(if i < 0 { s!("-") } else if d.vol.v[i] as i32 & 0xffff == Dungeon::NONE { s!("n") } else { cat!(d.vol.v[i] as i32 & 255, "/", d.vol.r[i]) }));
            }
            return b.to_str();
        }
        let shut: Set<i64> = d.walk_1(false);
        let open: Set<i64> = d.walk_1(true);
        if d.heart.peek().is_null() || d.book.peek().is_null() { return s!("no heart"); }
        if !DungeonTest::near(&shut, d.heart.peek()) { return s!("heart out of reach"); }
        if !DungeonTest::near(&shut, d.book.peek()) { return s!("pages out of reach"); }
        if d.vault.peek().is_null() { return s!("no treasure"); }
        if !DungeonTest::near(&open, d.vault.peek()) { return s!("treasure out of reach"); }
        if d.site.type_.get() != dungeon::Type::DEN && DungeonTest::near(&shut, d.vault.peek()) { return s!("treasure is not locked"); }
        let mut keepers: i32 = 0;
        let mut n: i32 = 0;
        let mut ids: i64 = 0;
        for w in d.dwellers.look() {
            if w.role.get() == Dungeon::BOSS {
                keepers += 1;
                if d.site.type_.get() != dungeon::Type::DEN && DungeonTest::near(&shut, &arr![w.x.get().floor() as i32, w.y.get() as i32,
                    w.z.get().floor() as i32]) { return s!("the keeper is not locked in"); }
            }
            if ids >> w.id.get() & 1 != 0 { return cat!("two with number ", w.id.get()); }
            ids |= 1_i64 << w.id.get();
            if w.out.get() { continue; }
            if !DungeonTest::near(&open, &arr![w.x.get().floor() as i32, w.y.get() as i32, w.z.get().floor() as i32]) { n += 1; }
        }
        if keepers != 1 { return cat!(keepers, " keepers"); }
        if n > 0 { return cat!(n, " of ", d.dwellers.size(), " dwellers out of reach"); }
        for q in d.rooms.look() {
            let mut in_: bool = false;
            for y in 0..3 {
                {
                    let mut z: i32 = -q.hz.get();
                    while z <= q.hz.get() {
                        {
                            let mut x: i32 = -q.hx.get();
                            while x <= q.hx.get() {
                                in_ |= open.contains(&Game::key(q.x.get() + x, q.y.get() + y, q.z.get() + z));
                                x += 1;
                            }
                        }
                        z += 1;
                    }
                }
            }
            if !in_ { return cat!("room ", q.use_.get(), " out of reach"); }
        }
        Str::NULL
    }
    // ------------------------------------------------------------ helpers for the play test
    /// The nearest dungeon of a type.
    pub fn find(g: &Ref<Game>, type_: i32, x: f64, z: f64) -> Ref<Dungeon> { DungeonTest::find_5(g, type_, x, z, rt::text::setting_is(&s!("under"))) }
    pub fn find_5(g: &Ref<Game>, type_: i32, x: f64, z: f64, under: bool) -> Ref<Dungeon> {
        let mut b: Ref<dungeon::Site> = Ref::NULL;
        let mut best: f64 = 1e9;
        {
            let mut r: f64 = 1000.;
            while b.is_null() && r < 12000. {
                for s in g.world.peek().gen_().deep_near(x, z, r).iter() {
                    if s.type_.get().ordinal() == type_ && (!under || s.deep.get()) && hypot(s.x.get() as f64 - x, s.z.get() as f64 - z) < best {
                        best = hypot(s.x.get() as f64 - x, s.z.get() as f64 - z);
                        b = s.clone();
                    }
                }
                r *= 2.;
            }
        }
        if b.is_null() { Ref::NULL } else { g.world.peek().gen_().dungeon(&b) }
    }
    /// Middle, floor and half size of the room with a use, or null.
    pub fn room(d: &Ref<Dungeon>, use_: &Str) -> Arr<i32> {
        for q in d.rooms.look() {
            if q.use_.get().name().equals(use_) { return arr![q.x.get(), q.y.get(), q.z.get(), q.hx.get(), q.hz.get()]; }
        }
        Arr::NULL
    }
    pub fn shut(g: &Ref<Game>, d: &Ref<Dungeon>) -> i32 {
        let mut n: i32 = 0;
        for o in d.locks.look() {
            let b: Arr<i32> = o.bars.get(o.bars.size() / 2);
            if g.world.peek().get(b[0], b[1], b[2]) & 255 == Props::BARS { n += 1; }
        }
        n
    }
    pub fn prompt(g: &Ref<Game>, p: &Arr<i32>) -> Str { g.delve.use_(p[0], p[1], p[2]) }
    pub fn use_(g: &Ref<Game>, p: &Arr<i32>) -> bool { g.delve.used(p[0], p[1], p[2]) }
    pub fn peace(g: &Ref<Game>, d: &Ref<Dungeon>) -> bool { g.delve.peaceful(d) }
}

