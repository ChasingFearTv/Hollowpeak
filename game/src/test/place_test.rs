#[allow(unused_imports)]
use crate::prelude::*;

/// Plans the buildings that stand alone: PlaceTest [seed] [cells across].
#[derive(Default)]
#[repr(C)]
pub struct PlaceTest {}
impl rt::Obj for PlaceTest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 444, name: "hp.PlaceTest", above: &[] };
}
/// What all of `PlaceTest` share.
#[derive(Default)]
pub struct PlaceTestStatics { pub first: Var<i32>, }
static PLACE_TEST_STATICS: rt::shared::Statics<PlaceTestStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl PlaceTest {
    #[inline]
    pub fn st() -> &'static PlaceTestStatics { PLACE_TEST_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PlaceTestStatics) { st.first.set(-1); }
    pub fn new() -> Ref<PlaceTest> {
        let it = Ref::<PlaceTest>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn main(a: &Arr<Str>) {
        let seed: i32 = if a.len() > 0 { parse_int(&a[0].clone()) } else { 1337 };
        let n: i32 = if a.len() > 1 { parse_int(&a[1].clone()) } else { 12 };
        for l in Lands::values().iter() {
            let g: Ref<Gen> = Gen::new(&gen_::Shared::new_2(seed, l));
            let bad: List<Str> = List::new();
            let slow: Arr<f64> = arr![0., 0.];
            let t0: i64 = nano_time();
            let all: List<Ref<Place>> = List::range(0, n * n).parallel().map(|&k: &i32| {
                let t: i64 = nano_time();
                let mut f: Ref<gen_::Feature> = Ref::NULL;
                {
                    let end = attempt(|| -> Flow<()> {
                        f = g.feature(rt::text::setting_int(&s!("t"), 8), k % n - n / 2, k / n - n / 2);
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) if e.is(Catch::Runtime) => { bad.add(cat!(e)); }
                        Err(e) => e.throw(),
                    }
                }
                let ms: f64 = (nano_time() - t) as f64 / 1e6;
                {
                    let _in = rt::threads::lock_of(slow.ref_id()).enter(); slow.set(0, max(slow[0], ms));
                    if !f.is_null() { slow.set(1, max(slow[1], f.cells.size() as f64)); }
                }
                return if f.is_null() { Ref::NULL } else { f.place.get() };
            }).filter(|a0: &Ref<Place>| !Any::of(a0.clone()).is_null());
            let m: Map<Str, i32> = Map::sorted();
            for p in all.look() {
                m.merge(p.site.type_.get().name().to_lower_case(), 1, |&a0: &i32, &a1: &i32| (a0 + a1));
                if p.site.type_.get() != place::Type::FARM && p.site.type_.get() != place::Type::INN
                    && p.chest.peek().is_null() { bad.add(cat!(p.site.type_.get(), " has no chest")); }
                if p.site.type_.get() == place::Type::FORSAKEN && p.houses.get() < 3 {
                    bad.add(cat!(p.site.name.get(), " has only ", p.houses.get(), " houses at ", p.site.x.get(), " ", p.site.z.get()));
                }
            }
            print!("{}", say!(&s!("%s: %d places in %d cells %s, slowest %.0f ms, most blocks %.0f, %d problems %s%n"), l.title, all.size(), n * n, m, slow[0],
                slow[1], bad.size(), bad.clone().limit(3)));
        }
    }
    pub fn find(g: &Ref<Game>, kind: i32, x: f64, z: f64) -> Ref<Place> {
        let q: Ref<Gen> = g.world.peek().gen_();
        let den: bool = !place::Type::values()[kind].lord.get().is_null();
        let T: i32 = if den { 9 } else { 8 };
        let C: i32 = if den { Lair::CELL } else { Place::CELL };
        {
            let mut r: i32 = 2;
            while r < 40 {
                let R: i32 = r;
                let cx: i32 = (x / C as f64).floor() as i32;
                let cz: i32 = (z / C as f64).floor() as i32;
                let w: i32 = 2 * r + 1;
                let b: Ref<Place> = List::range(0, w * w).parallel().map(|&k: &i32| {
                    let f: Ref<gen_::Feature> = q.feature(T, cx - R + k % w, cz - R + k / w);
                    return if f.is_null() { Ref::NULL } else { f.place.get() };
                }).filter(|p: &Ref<Place>| !p.is_null() && p.site.type_.get().ordinal() == kind).least_by(rt::list::by_double(|p: &Ref<Place>| hypot(p.site.x.get() as f64 - x, p.site.z.get() as f64 - z))).unwrap_or_else(|| Ref::NULL);
                if !b.is_null() { return b; }
                r *= 2;
            }
        }
        Ref::NULL
    }
    /// Puts a place of a kind here, whatever the land is like.
    pub fn stamp(g: &Ref<Game>, kind: i32, x: i32, y: i32, z: i32, seed: i32) -> Ref<Place> {
        let s: Ref<place::Site> = place::Site::new();
        s.x.set(x);
        s.y.set(y - 1);
        s.z.set(z);
        s.seed.set(seed);
        s.type_.set(place::Type::values()[kind]);
        s.bio.set(if s.type_.get().bios.len() == 0 { 0 } else { s.type_.get().bios[seed % s.type_.get().bios.len()] });
        s.key.set(seed as i64);
        s.state.set(g.world.peek().gen_().S.planet.state(x as f64, z as f64, &Arr::NULL));
        s.name.set(s.type_.get().names[0].replace(&s!("%"), &s!("Test")));
        let f: Ref<gen_::Feature> = gen_::Feature::new();
        let p: Ref<Place> = Place::new(&g.world.peek().gen_(), &s, &f);
        let w: Ref<World> = g.world.get();
        w.begin();
        for c in -27_i32..=27 {
            for a in -27_i32..=27 {
                {
                    let mut q: i32 = 0;
                    while q < (if max(a.abs(), c.abs()) > 15 && PlaceTest::st().first.get() >= 0 { 0 } else { 38 }) {
                        if w.get(x + a, y + q, z + c) != 0 { w.set(x + a, y + q, z + c, 0, 0); }
                        q += 1;
                    }
                }
                {
                    let mut q: i32 = 1;
                    while q < 5 && max(a.abs(), c.abs()) < 18 {
                        w.set(x + a, y - q, z + c, Blocks::GRASS, 0);
                        q += 1;
                    }
                }
            }
        }
        for c in f.cells.iter() {
            if c[1] > y - 5 { w.set(c[0], c[1], c[2], c[3], 0); }
        }
        w.end();
        if PlaceTest::st().first.get() < 0 { PlaceTest::st().first.set(seed); }
        p
    }
    pub fn garrison(g: &Ref<Game>, p: &Ref<Place>) -> List<Ref<Mob>> {
        g.places.held_2(p, true);
        g.mobs.clone().filter(|m: &Ref<Mob>| m.place.get() == *p)
    }
    pub fn use_(g: &Ref<Game>, p: &Arr<i32>) -> bool { g.places.used(p[0], p[1], p[2]) }
    /// Item and number a lord wants.
    pub fn wish(p: &Ref<Place>) -> Arr<i32> { Places::wish(p) }
    /// Tries the ways of the lizard folk: from every bed to work and to the well, and from the arch down to the well. {found, tried}
    pub fn ways(g: &Ref<Game>, p: &Ref<Place>) -> Arr<i32> {
        let mut bad: i32 = 0;
        let mut n: i32 = 0;
        let well: Arr<f64> = p.spots.get(0);
        let arch: Arr<f64> = arr![p.gate.peek()[0] as f64 + 0.5, p.gate.peek()[1] as f64, p.gate.peek()[2] as f64 + 0.5];
        let l: List<Arr<Arr<f64>>> = List::new();
        l.add(arr![arch.clone(), well.clone()]);
        l.add(arr![well.clone(), arch.clone()]);
        for q in p.spots.look() { l.add(arr![well.clone(), q.clone()]); }
        for q in p.people().iter() {
            let bed: Arr<f64> = arr![q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5];
            l.add(arr![bed.clone(), well.clone()]);
            if q[4] >= 0 {
                let w: Arr<f64> = arr![q[3] as f64 + 0.5, q[4] as f64, q[5] as f64 + 0.5];
                l.add(arr![bed.clone(), w.clone()]);
                l.add(arr![w.clone(), bed.clone()]);
            }
        }
        for w in l.look() {
            if w[1].clone() == well && w[0].clone() == well { continue; }
            n += 1;
            let y: f64 = g.world.peek().floor(w[0][0], w[0][1] + 1.2, w[0][2]);
            let r: Ref<Route> = Route::new(g.world.peek(), w[0][0], y, w[0][2], &w[1]);
            while !r.done.get() { r.step(100000); }
            if r.way.peek().is_null() {
                bad += 1;
                let a: Arr<f64> = PlaceTest::local(p, &w[0]);
                let b: Arr<f64> = PlaceTest::local(p, &w[1]);
                print!("{}", say!(&s!("        no way from %.0f %.0f %.0f (floor %.1f) to %.0f %.0f %.0f, %s%n"), a[0], a[1], a[2], y - p.top.get() as f64,
                    b[0], b[1], b[2], r.note()));
            }
        }
        arr![n - bad, n]
    }
    /// A plan of what can be reached on foot from the well: the height of the floor (a = 10), '#' none. '?' marks a floor nobody gets to from there.
    pub fn plan(g: &Ref<Game>, p: &Ref<Place>) {
        let s: Arr<f64> = p.spots.get(0);
        let r: Ref<Route> = Route::new(g.world.peek(), s[0], s[1], s[2], &s);
        let seen: Map<i64, f64> = Map::new();
        let d: Deque<Arr<f64>> = Deque::new();
        d.add(arr![s[0], g.world.peek().floor(s[0], s[1] + 1.2, s[2]), s[2]]);
        while !d.is_empty() {
            let c: Arr<f64> = d.poll();
            for k in 0..4 {
                let x: f64 = c[0] + (if k == 0 { 1 } else if k == 1 { -1 } else { 0 }) as f64;
                let z: f64 = c[2] + (if k == 2 { 1 } else if k == 3 { -1 } else { 0 }) as f64;
                if hypot(x - p.site.x.get() as f64, z - p.site.z.get() as f64) > 90. || !g.world.peek().ready(x, z) { continue; }
                let h: f64 = r.stand(x, z, c[1]);
                if h != h || h > (p.top.get() + 9) as f64 { continue; }
                let key: i64 = x.floor() as i64 * 100003 * 1000 + z.floor() as i64 * 1000 + round(h * 2. - (p.top.get() * 2) as f64);
                if seen.put_if_absent(key, h).is_none() { d.add(arr![x, h, z]); }
            }
        }
        let top: Map<i64, f64> = Map::new();
        for e in seen.entries().iter() {
            let q: i64 = floor_div_l(e.get_key(), 1000);
            top.merge(e.get_key() - floor_mod_l(e.get_key(), 1000), e.get_value(), |&a0: &f64, &a1: &f64| max(a0, a1));
        }
        for z in -32..=44 {
            let b: Text = Text::of(&say!(&s!("%4d "), z));
            for x in -32..=32 {
                let mut X: f64 = x as f64;
                let mut Z: f64 = z as f64;
                {
                    let mut t: i32 = 0;
                    while t < p.site.turns.get() {
                        let n: f64 = -Z;
                        Z = X;
                        X = n;
                        t += 1;
                    }
                }
                let wx: f64 = p.site.x.get() as f64 + 0.5 + X;
                let wz: f64 = p.site.z.get() as f64 + 0.5 + Z;
                let mut h: Option<f64> = None;
                for lvl in 0..90 {
                    let v: Option<f64> = seen.get(&(wx.floor() as i64 * 100003 * 1000 + wz.floor() as i64 * 1000 + lvl as i64));
                    if !v.is_none() { h = v; }
                }
                if !h.is_none() {
                    let v: i32 = round(h.unwrap_or_else(|| rt::shared::null()) - p.top.get() as f64) as i32;
                    b.append(&((if v < 10 { '0' as u16 as i32 + max(0, v) } else { 'a' as u16 as i32 + v - 10 }) as u16));
                } else {
                    let f: f64 = r.stand(wx, wz, p.top.get() as f64 + 4.1);
                    b.append(&(if f == f { '?' as u16 } else { '#' as u16 }));
                }
            }
            println!("{}", &cat!("        |", b));
        }
    }
    /// What stands around somebody: block numbers of three layers, and how they move.
    pub fn around(g: &Ref<Game>, m: &Ref<Mob>) {
        for z in -2..=2 {
            let s: Text = Text::of(&s!("      "));
            for y in -1..=2 {
                for x in -2..=2 {
                    let v: i32 = g.world.peek().get(m.m.x().floor() as i32 + x, (m.m.y() + 0.1).floor() as i32 + y, m.m.z().floor() as i32 + z);
                    s.append(&say!(&s!("%4d/%-3d"), v & 255, v >> 8 & 127));
                }
                s.append(&s!(" |"));
            }
            println!("{}", &cat!(s));
        }
        for i in 0..3 {
            let x: f64 = m.m.x();
            let z: f64 = m.m.z();
            print!("{}", say!(&s!("       at %.2f %.3f %.2f speed %.2f %.2f %.2f wall %b stun %.1f mate %b chat %b%n"), x, m.m.y(), z, m.m.vx(), m.m.vy(),
                m.m.vz(), m.m.wall(), m.stun(), !m.mate().is_null(), m.chatting()));
            for o in g.mobs.look() {
                if *o != *m && o.dist(m.up_to::<Actor>()) < 1.2 {
                    print!("{}", say!(&s!("       near %s %.2f %.2f %.2f%n"), o.name.get(), o.m.x(), o.m.y(), o.m.z()));
                }
            }
            for k in 0..4 { g.frame(0.05); }
        }
    }
    /// Where somebody is trying to go.
    pub fn way(m: &Ref<Mob>, p: &Ref<Place>) -> Str {
        {
            let end = attempt(|| -> Flow<Str> {
                let r: Ref<Route> = m.life.get().route.get();
                if r.is_null() || r.way.peek().is_null() { return Flow::Return(s!("no route")); }
                let s: Text = Text::of(&cat!("wall ", m.m.wall(), " ground ", m.m.ground(), " step ", m.m.step(), " w ", m.m.w(), ", ", r.at.get(), " of ",
                    r.way.peek().size(), ":"));
                {
                    let mut i: i32 = max(0, r.at.get() - 2);
                    while i < min(r.way.peek().size(), r.at.get() + 5) {
                        let q: Arr<f64> = PlaceTest::local(p, r.way.peek().at(i));
                        s.append(&say!(&s!(" (%.0f %.2f %.0f)"), q[0], q[1], q[2]));
                        i += 1;
                    }
                }
                return Flow::Return(s.to_str());
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Only(ExKind::Runtime)) => { return e.to_str(); }
                Err(e) => e.throw(),
            }
        }
    }
    /// From the world into the plan of the village.
    pub fn local(p: &Ref<Place>, q: &Arr<f64>) -> Arr<f64> {
        if p.is_null() { return arr![q[0] - 0.5, q[1], q[2] - 0.5]; }
        let mut x: f64 = q[0] - p.site.x.get() as f64 - 0.5;
        let mut z: f64 = q[2] - p.site.z.get() as f64 - 0.5;
        {
            let mut t: i32 = 0;
            while t < p.site.turns.get() {
                let n: f64 = z;
                z = -x;
                x = n;
                t += 1;
            }
        }
        arr![x, q[1] - p.top.get() as f64, z]
    }
    pub fn angry(g: &Ref<Game>, p: &Ref<Place>) -> bool { g.places.angry(p) }
    pub fn here(g: &Ref<Game>) -> Str {
        if g.places.here.peek().is_null() { s!("") } else { g.places.here.peek().site.type_.get().name() }
    }
    /// Which way the front looks.
    pub fn front(p: &Ref<Place>) -> Arr<i32> {
        let mut x: i32 = 0;
        let mut z: i32 = 1;
        {
            let mut t: i32 = 0;
            while t < p.site.turns.get() {
                let n: i32 = -z;
                z = x;
                x = n;
                t += 1;
            }
        }
        arr![x, z]
    }
}

