#[allow(unused_imports)]
use crate::prelude::*;

/// Looks for villages around the start in every kind of world and checks that each one is complete. TownTest [seed] [villages per world].
#[derive(Default)]
#[repr(C)]
pub struct TownTest {}
impl rt::Obj for TownTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 446, name: "hp.TownTest", above: &[] };
}
/// What all of `TownTest` share.
#[derive(Default)]
pub struct TownTestStatics { pub MUST: Fin<Arr<Job>>, }
static TOWN_TEST_STATICS: rt::shared::Statics<TownTestStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl TownTest {
    #[inline]
    pub fn st() -> &'static TownTestStatics { TOWN_TEST_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TownTestStatics) {
        Fin::init(&st.MUST, arr![Job::ELDER, Job::SMITH, Job::FARMER, Job::ENCHANTER, Job::MERCHANT]);
    }
    pub fn new() -> Ref<TownTest> {
        let it = Ref::<TownTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let want: i32 = if a.len() > 1 { parse_int(&a[1].clone()) } else { 14 };
        let only: i32 = rt::text::setting_int(&s!("style"), -1);
        let bad: i32 = List::of_arr(&Lands::values()).filter(|&l: &Lands| only < 0 || l.ordinal() == only).parallel().map(|&l: &Lands| TownTest::world(seed, l,
            want)).sum();
        println!("{}", &cat!(bad, " villages incomplete"));
        std::process::exit(if bad > 0 { 1 } else { 0 });
    }
    /// Marks the lair of a town as read or as beaten.
    pub fn flags(g: &Ref<Game>, q: &Ref<town::Site>, read: bool) {
        let s: Ref<dungeon::Site> = g.world.peek().gen_().deep(0, floor_div(q.x.get(), g.world.peek().main.spacing()), floor_div(q.z.get(),
            g.world.peek().main.spacing()));
        g.delve.deed(&s).flags.or(if read { Delve::READ } else { Delve::WON });
    }
    /// A leaf is found, or a place is put right in peace.
    pub fn leaf(g: &Ref<Game>, peace: bool) {
        if peace { g.leaves.peace(); } else { g.leaves.leaf(); }
    }
    // Tries the way from every bed of a loaded village to the place of work and to the square: {found, tried}.
    /// The record of the first one with this job in a settlement: bed, work, job.
    pub fn lives(g: &Ref<Game>, q: &Ref<town::Site>, j: Job) -> Arr<i32> {
        for n in g.world.peek().main.feature(0, floor_div(q.x.get(), g.world.peek().main.spacing()), floor_div(q.z.get(),
            g.world.peek().main.spacing())).npcs.look() {
            if Job::of(n[7]) == j { return n.clone(); }
        }
        Arr::NULL
    }
    pub fn ways(g: &Ref<Game>, q: &Ref<town::Site>) -> Arr<i32> {
        let f: Ref<gen_::Feature> = g.world.peek().main.feature(0, floor_div(q.x.get(), g.world.peek().main.spacing()), floor_div(q.z.get(),
            g.world.peek().main.spacing()));
        let square: Arr<f64> = f.town.peek().spots.get(0);
        let mut bad: i32 = 0;
        let mut n: i32 = 0;
        let t0: i64 = nano_time();
        let mut cells: i64 = 0;
        for p in f.npcs.look() {
            let bed: Arr<f64> = arr![p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5];
            let work: Arr<f64> = if p[4] < 0 { Arr::NULL } else { arr![p[3] as f64 + 0.5, p[4] as f64, p[5] as f64 + 0.5] };
            for to in arr![work.clone(), square.clone()].iter() {
                if to.is_null() || !g.world.peek().ready(to[0], to[2]) || !g.world.peek().ready(bed[0], bed[2]) { continue; }
                let y: f64 = g.world.peek().floor(bed[0], bed[1] + 1.2, bed[2]);
                let r: Ref<Route> = Route::new(g.world.peek(), bed[0], y, bed[2], &to);
                while !r.done.get() { cells += r.step(100000) as i64; }
                n += 1;
                if r.way.peek().is_null() {
                    bad += 1;
                    print!("{}", say!(&s!("        no way for %s from bed %.0f %.0f %.0f (floor %.1f) to %s %.0f %.0f %.0f, %s%n"), Job::of(p[7]), bed[0],
                        bed[1], bed[2], y, if to == square { s!("the square") } else { s!("work") }, to[0], to[1], to[2], r.note()));
                }
            }
        }
        print!("{}", say!(&s!("        %d cells searched, %.2f ms per 1000%n"), cells, (nano_time() - t0) as f64 / 1e3 / max(1, cells) as f64));
        arr![n - bad, n]
    }
    /// The next big town, with lizard folk or without: its place, or null.
    pub fn big(g: &Ref<Game>, x: f64, z: f64, mixed: bool) -> Ref<town::Site> {
        let q: Ref<Gen> = g.world.peek().main.clone();
        let mut b: Ref<town::Site> = Ref::NULL;
        let mut bd: f64 = 1e18;
        for i in -5..5 {
            for j in -5..5 {
                let s: Ref<town::Site> = q.site(i, j);
                if s.is_null() || s.size.get() < 2 { continue; }
                let d: f64 = hypot(s.x.get() as f64 - x, s.z.get() as f64 - z);
                if d < bd && q.town_at(s.x.get() as f64, s.z.get() as f64, 5.).mixed.get() == mixed {
                    bd = d;
                    b = s.clone();
                }
            }
        }
        b
    }
    /// The manor: where its door is and which way it looks (dx, dz).
    pub fn manor(t: &Ref<Town>) -> Arr<f64> {
        for l in t.lots.look() {
            if l.p.peek().job.get() == Job::RULER {
                let w: Arr<i32> = l.p.peek().work.get();
                let k: f64 = hypot(w[0] as f64, w[2] as f64);
                return arr![l.x.get() as f64 + 0.5, l.y.get() as f64, l.z.get() as f64 + 0.5, round(-w[0] as f64 / k) as f64, round(-w[2] as f64 / k) as f64];
            }
        }
        Arr::NULL
    }
    pub fn state(g: &Ref<Game>, t: &Ref<Town>) -> Str { Court::state(g, t) }
    pub fn missing(g: &Ref<Game>, t: &Ref<Town>) -> List<Arr<i32>> { g.missing(t) }
    /// What is talked about here today.
    pub fn talk(g: &Ref<Game>, m: &Ref<Mob>) -> Set<Str> {
        let s: Set<Str> = Set::linked();
        for i in 0..300 {
            let q: Str = g.gossip.tell(m, &Ref::NULL, i % 7);
            if !q.is_null() { s.add(q.clone()); }
        }
        s
    }
    pub fn told(g: &Ref<Game>, m: &Ref<Mob>, k: i32) -> Str { g.gossip.told(m, k) }
    pub fn chest(g: &Ref<Game>, p: &Arr<i32>) -> Ref<Bag> { g.chest(p[0], p[1], p[2]) }
    /// The gates of the town around the hero: x, y, z, side, shut or not.
    pub fn gates(g: &Ref<Game>) -> Arr<Arr<i32>> {
        let t: Ref<Town> = g.watch.town();
        if t.is_null() || t.ward.peek().is_null() { return Arr::<Arr<i32>>::new(0); }
        let r: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(t.ward.peek().gates.size());
        for i in 0..r.len() {
            let o: Ref<ward::Gate> = t.ward.peek().gates.get(i);
            let mut shut: bool = false;
            for b in o.bars.look() { shut |= g.world.peek().get(b[0], b[1], b[2]) == b[3]; }
            r.set(i, arr![o.x.get(), o.y.get(), o.z.get(), o.side.get(), if shut { 1 } else { 0 }, o.bars.at(0)[0], o.bars.at(0)[1], o.bars.at(0)[2],
                t.ward.peek().level.get()]);
        }
        r
    }
    pub fn raid_gate(g: &Ref<Game>) -> Arr<i32> {
        let o: Ref<ward::Gate> = g.watch.at.get();
        if o.is_null() { Arr::NULL } else { arr![o.x.get(), o.y.get(), o.z.get(), o.side.get()] }
    }
    /// Raiders and guards in a few words.
    pub fn raid(g: &Ref<Game>) -> Str {
        let s: Text = Text::new();
        let mut folk: i32 = 0;
        for m in g.mobs.look() {
            if !m.life.peek().is_null() {
                folk += 1;
                if m.life.peek().job.get() == Job::GUARD {
                    s.append(&say!(&s!(" G(%.0f %.0f %.0f d%d%s%s)"), m.m.x(), m.m.y(), m.m.z(), m.life.peek().duty(),
                        if !m.target().is_null() { s!("!") } else { s!("") }, if m.dead() { s!("x") } else { s!("") }));
                }
            } else if !m.march.peek().is_null() {
                s.append(&say!(&s!(" %s(%.0f %.0f %.0f hp%.0f%s%s)"), m.kind.get(), m.m.x(), m.m.y(), m.m.z(), m.hp(),
                    if !m.target().is_null() { s!("!") } else { s!("") }, if m.dead() { s!("x") } else { s!("") }));
            }
        }
        cat!(folk, " people;", s)
    }
    pub fn knock(g: &Ref<Game>, o: &Arr<i32>) -> bool { g.watch.knock(o[5], o[6], o[7]) }
    /// Is a house enclosed? Walks outwards from its door over open ground and must not get away except through a gate.
    pub fn inside(v: &Ref<Town>, q: &Ref<town::Lot>) -> bool {
        let d: Deque<Arr<i32>> = Deque::new();
        let seen: Set<i64> = Set::new();
        d.add(arr![q.x.get(), q.z.get()]);
        seen.add(Settle::key(q.x.get(), q.z.get()));
        while !d.is_empty() {
            let c: Arr<i32> = d.poll();
            if hypot((c[0] - v.site.x.get()) as f64, (c[1] - v.site.z.get()) as f64) > v.site.radius.get() + 45. { return false; }
            for k in 0_i32..4 {
                let x: i32 = c[0] + (if k == 0 { 1 } else if k == 1 { -1 } else { 0 });
                let z: i32 = c[1] + (if k == 2 { 1 } else if k == 3 { -1 } else { 0 });
                if v.ward.peek().on(x, z) || !seen.add(Settle::key(x, z)) || v.at(x, z)[0] < Blocks::SEA as f64 + 0.8 || v.at(x, z)[1] < 1. { continue; }
                let mut gate: bool = false;
                for g in v.ward.peek().gates.look() {
                    gate |= (x - g.x.get()).abs() < 8 && (z - g.z.get()).abs() < 8 && (if g.side.get() < 2 { x == g.x.get() } else { z == g.z.get() });
                }
                if !gate { d.add(arr![x, z]); }
            }
        }
        true
    }
    /// Builds sample houses of one style on a platform in the air, for pictures. Returns the names.
    pub fn gallery(g: &Ref<Game>, style: i32, cx: i32, y: i32, cz: i32, jobs: &Arr<Str>, seed: i32) -> Str {
        let all: Arr<Ref<houses::Style>> = arr![Houses::st().VALE.clone(), Houses::st().HILL.clone(), Houses::st().PINE.clone(), Houses::st().DESERT.clone(),
            Houses::st().BLOSSOM.clone(), Houses::st().FEN.clone(), Houses::st().STEPPE.clone(), Houses::st().GROVE.clone()];
        let d: Ref<Houses> = Houses::new(&all[style], &Random::new(seed as i64), 0xc8393a, 0xe8b43c);
        let w: Ref<World> = g.world.get();
        let out: Text = Text::of(&all[style].clone().town);
        w.begin();
        for x in -48..=48 {
            for z in -24..=26 {
                if w.ready((cx + x) as f64, (cz + z) as f64) {
                    w.set(cx + x, y, cz + z, Blocks::GRASS, 60);
                    w.set(cx + x, y - 1, cz + z, Blocks::DIRT, 100);
                    w.set(cx + x, y + 1, cz + z, Blocks::AIR, -60);
                }
            }
        }
        let mut x: i32 = cx - 44;
        let mut row: i32 = 0;
        for j in jobs.iter() {
            let p: Ref<houses::Plan> = d.build(Job::value_of(&j));
            let width: i32 = p.x1.get() - p.x0.get() + 4;
            if x + width > cx + 46 {
                x = cx - 44;
                row += 1;
            }
            if row > 1 { break; }
            for c in p.b.peek().cells.iter() {
                let X: i32 = x - p.x0.get() + c[0];
                let Z: i32 = cz + 14 - row * 24 + c[2];
                let Y: i32 = y + 1 + c[1];
                if w.ready(X as f64, Z as f64) {
                    w.set(X, Y, Z, c[3], if Blocks::st().KIND[c[3] & 255] as i32 == Blocks::K_AIR as i32 { -60 } else { 0 });
                }
            }
            out.append(&s!(", ")).append(&j);
            x += width;
        }
        w.end();
        out.to_str()
    }
    pub fn world(seed: i32, lands: Lands, want: i32) -> i32 {
        let g: Ref<Gen> = Gen::new(&gen_::Shared::new_2(seed, lands));
        let mut bad: i32 = 0;
        let mut houses: i32 = 0;
        let mut folk: i32 = 0;
        let mut cells: i32 = 0;
        let l: List<Ref<town::Site>> = List::new();
        let t0: i64 = nano_time();
        let mut worst: f64 = 0.;
        let q0: i32 = rt::text::setting_int(&s!("reach"), 5);
        for i in -q0..q0 {
            for j in -q0..q0 {
                cells += 1;
                let s: Ref<town::Site> = g.site(i, j);
                if !s.is_null() { l.add(s.clone()); }
            }
        }
        if rt::text::setting_is(&s!("slow")) {
            println!("{}", &cat!(lands, " sites ", (nano_time() - t0) as f64 / 1e9, " s for ", cells, " cells"));
        }
        let each: f64 = (nano_time() - t0) as f64 / 1e6 / cells as f64;
        l.sort(rt::list::by_double(|s: &Ref<town::Site>| hypot(s.x.get() as f64, s.z.get() as f64)));
        let found: i32 = l.size();
        if found > want { l.drop_range(want, found); }
        let walls: Arr<i32> = Arr::<i32>::new(4);
        let used: Arr<i32> = Arr::<i32>::new(256);
        let in_: Arr<i32> = Arr::<i32>::new(256);
        let mut gates: i32 = 0;
        let guards: i32 = 0;
        let jobs: Map<Job, i32> = Map::sorted();
        let kinds: Map<Str, i32> = Map::sorted();
        let out: Text = Text::new();
        let mut n: i32 = 0;
        for s in l.iter() {
            let t: i64 = nano_time();
            let v: Ref<Town> = g.town_at(s.x.get() as f64, s.z.get() as f64, 5.);
            worst = max(worst, (nano_time() - t) as f64 / 1e6);
            let has: Set<Job> = Set::sorted();
            for q in v.lots.look() {
                houses += 1;
                has.add(q.p.peek().job.get());
            }
            let f: Ref<gen_::Feature> = g.feature(0, floor_div(s.x.get(), g.spacing()), floor_div(s.z.get(), g.spacing()));
            for p in f.npcs.look() {
                folk += 1;
                jobs.merge(Job::of(p[7]), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
            }
            kinds.merge(cat!(s.style.get().town, " ", s.size.get()), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
            let here: Arr<bool> = Arr::<bool>::new(256);
            for c in f.cells.look() {
                used.add(c[3] & 255, 1);
                here.set(c[3] & 255, true);
            }
            for c in f.paint.values().iter() {
                for e in 4..6 {
                    used.add(c[e] & 255, 1);
                    here.set(c[e] & 255, true);
                }
            }
            for e in 0..256 {
                if here[e] { in_.add(e, 1); }
            }
            if rt::num::inc(&mut n) < 4 {
                out.append(&say!(&s!("    %s (%s, size %d, biome %d, %d buildings, %d people) at %d %d%n"), s.name.get(), s.style.get().town, s.size.get(),
                    s.bio.get(), v.lots.size() - 1, f.npcs.size(), s.x.get(), s.z.get()));
            }
            if v.ward.peek().is_null() || v.ward.peek().gates.is_empty() {
                bad += 1;
                walls.add(3, 1);
                out.append(&say!(&s!("    NO WALL: %s, %s size %d at %d %d%n"), s.name.get(), s.style.get().town, s.size.get(), s.x.get(), s.z.get()));
            } else {
                walls.add(v.ward.peek().level.get(), 1);
                gates += v.ward.peek().gates.size();
                for q in v.lots.look() {
                    if q.p.peek().beds.size() > 0 && !TownTest::inside(&v, q) {
                        bad += 1;
                        out.append(&say!(&s!("    OUTSIDE THE WALL: %s of %s at %d %d%n"), q.p.peek().b.peek().name, s.name.get(), q.x.get(), q.z.get()));
                    }
                }
            }
            if s.size.get() == 2 && !has.contains(&Job::RULER) {
                bad += 1;
                out.append(&say!(&s!("    NO MANOR: %s, %s at %d %d%n"), s.name.get(), s.style.get().town, s.x.get(), s.z.get()));
            }
            if v.mixed.get() { kinds.merge(s!("mixed"), 1, |&a0: &i32, &a1: &i32| (a0 + a1)); }
            for p in f.npcs.look() {
                if p[8] >> 20 > 0 { kinds.merge(s!("lizards"), 1, |&a0: &i32, &a1: &i32| (a0 + a1)); }
            }
            for j in TownTest::st().MUST.iter() {
                if !has.contains(&j) {
                    bad += 1;
                    out.append(&say!(&s!("    LACKS %s: %s, %s size %d at %d %d%n"), j, s.name.get(), s.style.get().town, s.size.get(), s.x.get(), s.z.get()));
                }
            }
        }
        if rt::text::setting_is(&s!("pieces")) {
            let q: Text = Text::of(&cat!("PIECES ", lands, " ", n, "|"));
            for e in 1..256 {
                if Furniture::exact(e) {
                    q.append(&Items::st().DEF[e].clone().name).append(&(':' as u16)).append(&used[e]).append(&(':' as u16)).append(&in_[e]).append(&('|' as u16));
                }
            }
            println!("{}", &cat!(q));
        }
        print!("{}", say!(&s!("%s: %d of %d cells have a village (%.1f ms each), %.1f houses, %.1f people, slowest plan %.0f ms%n    fences %d, palisades %d, walls %d, none %d; %d gates%n%s    %s%n    %s%n"), lands, found, cells, each, houses as f64 / n as f64, folk as f64 / n as f64, worst, walls[0], walls[1], walls[2], walls[3], gates, out, kinds, jobs));
        bad
    }
}

