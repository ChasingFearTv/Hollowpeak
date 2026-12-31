#[allow(unused_imports)]
use crate::prelude::*;

/// What the tests of realms need to see of the game.
pub struct RealmTest;
#[allow(dead_code)]
impl RealmTest {
    /// The nearest dungeon of a type (its number), looked for among the deep places of realms.
    pub fn find(g: &Ref<Game>, type_: i32, x: f64, z: f64) -> Ref<Dungeon> {
        {
            let mut r: f64 = 900.;
            while r < 9000. {
                let mut b: Ref<dungeon::Site> = Ref::NULL;
                let mut best: f64 = r;
                for s in g.world.peek().gen_().deep_near(x, z, r).iter() {
                    if s.type_.get().ordinal() == type_ && hypot(s.x.get() as f64 - x, s.z.get() as f64 - z) < best {
                        b = s.clone();
                        best = hypot(s.x.get() as f64 - x, s.z.get() as f64 - z);
                    }
                }
                if !b.is_null() { return g.world.peek().gen_().dungeon(&b); }
                r *= 1.6;
            }
        }
        Ref::NULL
    }
    pub fn home(m: &Ref<Mob>) -> Str {
        if m.life.peek().is_null() { s!("without a home") } else {
            cat!(if !m.life.peek().town.is_null() { cat!("of ", m.life.peek().town.site.name.get()) } else if !m.life.peek().place.is_null() { cat!("of ",
                m.life.peek().place.site.name.get()) } else { s!("of nowhere") }, ", ", m.life.peek().job.get())
        }
    }
    pub fn place(g: &Ref<Game>) -> Str {
        if g.places.ruin.peek().is_null() { s!("nothing") } else { g.places.ruin.peek().name.clone() }
    }
    pub fn charted(g: &Ref<Game>, u: &Ref<Ruin>) -> bool {
        for p in g.places.ruins().iter() {
            if p[0].clone().take::<i32>() == u.x.get() && p[1].clone().take::<i32>() == u.z.get() { return true; }
        }
        false
    }
    pub fn nearest(g: &Ref<Game>, kind: &Str) -> Ref<Found> {
        let s: Ref<finder::Site> = Finder::nearest(&g.world.peek().gen_(), kind, g.player.peek().a.m.x(), g.player.peek().a.m.z());
        if s.is_null() { Ref::NULL } else { Found::new(&s.id, &s.name, &s.about, s.x, s.y, s.z, s.far) }
    }
    pub fn clock(g: &Ref<Game>) -> f64 { g.play_time.get() }
    pub fn heart(t: &Ref<Town>) -> Arr<f64> { t.spots.get(0) }
    pub fn reading(g: &Ref<Game>) -> bool { g.menu.screen.get() == Menu::READ }
    pub fn answer(d: &Ref<Dungeon>) -> Arr<i32> { d.answer.get() }
    pub fn stairs(d: &Ref<Dungeon>) -> List<Arr<i32>> { d.stairs.clone() }
    pub fn state(g: &Ref<Game>, d: &Ref<Dungeon>) -> Arr<i8> { g.delve.deed(&d.site).state.peek().copy() }
    pub fn solved(g: &Ref<Game>, d: &Ref<Dungeon>) -> bool { g.delve.deed(&d.site).is(Delve::SOLVED) }
    pub fn due(g: &Ref<Game>, d: &Ref<Dungeon>) -> i32 {
        let q: Deque<Arr<i32>> = g.delve.deed(&d.site).due.get();
        if q.is_null() { -1 } else { q.size() }
    }
    /// A way as villagers find it, or null.
    pub fn way(g: &Ref<Game>, x: f64, y: f64, z: f64, to: &Arr<f64>) -> List<Arr<f64>> {
        let r: Ref<Route> = Route::new(g.world.peek(), x, y, z, to);
        r.run();
        r.way.get()
    }
    pub fn chest(g: &Ref<Game>, p: &Arr<i32>) -> Ref<Bag> { g.chest(p[0], p[1], p[2]) }
    pub fn gates(g: &Ref<Game>, d: &Ref<Dungeon>) -> i32 {
        let mut n: i32 = 0;
        let v: Ref<dungeon::Vol> = d.vol.clone();
        {
            let mut z: i32 = v.z0.get();
            while z < v.z0.get() + v.d.get() {
                {
                    let mut x: i32 = v.x0.get();
                    while x < v.x0.get() + v.w.get() {
                        {
                            let mut y: i32 = v.y0.get();
                            while y < v.y0.get() + v.h.get() {
                                let q: i32 = v.get(x, y, z);
                                if q != Dungeon::NONE && q & 255 == Props::BARS && g.world.peek().ready(x as f64, z as f64) && g.world.peek().get(x, y,
                                    z) & 255 == Props::BARS { n += 1; }
                                y += 1;
                            }
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
        n
    }
    /// Who is around, by the place where they were born: name, work and home.
    pub fn people(g: &Ref<Game>, far: f64) -> Map<i64, Str> {
        let l: Map<i64, Str> = Map::sorted();
        for m in g.mobs.look() {
            if m.kind.get() == actor::Kind::FOLK && !m.life.peek().is_null() && !m.life.peek().town.is_null() && hypot(m.m.x() - g.player.peek().a.m.x(),
                m.m.z() - g.player.peek().a.m.z()) < far { l.put_quiet(m.npc_key(), cat!(m.name.get(), " ", RealmTest::home(m))); }
        }
        l
    }
    /// Where to stand and look for pictures of the nearest settlement of a kind: name, eye, target. Eyes with y 0 stand on the ground.
    pub fn views(g: &Ref<Game>, kind: &Str, x: f64, z: f64) -> Map<Str, Arr<f64>> {
        let l: Map<Str, Arr<f64>> = Map::linked();
        let s: Ref<finder::Site> = Finder::nearest(&g.world.peek().gen_(), kind, x, z);
        if s.is_null() { return l; }
        let t: Ref<Town> = g.world.peek().gen_().town_at(s.x, s.z, 5.);
        let cx: f64 = t.site.x.get() as f64 + 0.5;
        let cz: f64 = t.site.z.get() as f64 + 0.5;
        let cy: f64 = t.site.y.get() as f64;
        println!("{}", &cat!(kind, " ", t.site.name.get(), ", ", t.site.about(), " at ", t.site.x.get(), " ", t.site.y.get(), " ", t.site.z.get(), ", ",
            t.realm.buildings, " buildings, ", t.realm.rooms, " rooms, ", t.folk().size(), " people"));
        let R: f64 = t.site.radius.get();
        let mut side: i32 = 0;
        let mut low: f64 = 1e9;
        for k in 0..12 {
            let mut h: f64 = 0.;
            {
                let mut f: f64 = 0.9;
                while f < 1.5 {
                    let c: Ref<gen_::Col> = gen_::Col::new();
                    g.world.peek().main.column(cx + (k as f64 * PI / 6.).cos() * R * f, cz + (k as f64 * PI / 6.).sin() * R * f, &c);
                    h = max(h, c.h.get());
                    f += 0.2;
                }
            }
            if h < low {
                low = h;
                side = k;
            }
        }
        l.put_quiet(s!("skyline"), arr![cx + (side as f64 * PI / 6.).cos() * R * 1.35, max(cy + 30., low + 14.), cz + (side as f64 * PI / 6.).sin() * R * 1.35,
            cx, cy + 4., cz]);
        l.put_quiet(s!("above"), arr![cx - R * 0.55, cy + 95., cz + R * 0.6, cx, cy, cz]);
        if !t.ward.peek().is_null() && !t.ward.peek().gates.is_empty() {
            let q: Ref<ward::Gate> = t.ward.peek().gates.get(0);
            let dx: i32 = if q.side.get() == 1 { 1 } else if q.side.get() == 0 { -1 } else { 0 };
            let dz: i32 = if q.side.get() == 3 { 1 } else if q.side.get() == 2 { -1 } else { 0 };
            l.put_quiet(s!("gate"), arr![(q.x.get() + dx * 19 + dz * 3) as f64 + 0.5, 0., (q.z.get() + dz * 19 + dx * 3) as f64 + 0.5, q.x.get() as f64 + 0.5,
                q.y.get() as f64 + 3.5, q.z.get() as f64 + 0.5]);
        }
        let h: Arr<f64> = if t.spots.is_empty() { arr![cx, cy, cz] } else { t.spots.get(0) };
        l.put_quiet(s!("market"), arr![cx + t.plaza.get() as f64 * 0.9, 0., cz + t.plaza.get() as f64 * 0.9, cx - 6., cy + 2.6, cz - 6.]);
        let mut far: Ref<town::Lot> = Ref::NULL;
        let mut craft: Ref<town::Lot> = Ref::NULL;
        for o in t.lots.look() {
            let d: f64 = hypot(o.x.get() as f64 - cx, o.z.get() as f64 - cz);
            if !o.p.peek().beds.is_empty() && o.p.peek().job.get() == Job::VILLAGER && d < R * 0.85 && (far.is_null() || d > hypot(far.x.get() as f64 - cx,
                far.z.get() as f64 - cz)) { far = o.clone(); }
            if o.p.peek().job.get() == Job::SMITH && craft.is_null() { craft = o.clone(); }
        }
        if !far.is_null() {
            let mx: f64 = (far.x0.get() + far.x1.get()) as f64 / 2. + 0.5;
            let mz: f64 = (far.z0.get() + far.z1.get()) as f64 / 2. + 0.5;
            let mut ox: f64 = far.x.get() as f64 + 0.5 - mx;
            let mut oz: f64 = far.z.get() as f64 + 0.5 - mz;
            let n: f64 = hypot(ox, oz) + 0.01;
            ox /= n;
            oz /= n;
            l.put_quiet(s!("lane"), arr![far.x.get() as f64 + 0.5 + ox * 5. - oz * 9., 0., far.z.get() as f64 + 0.5 + oz * 5. + ox * 9., far.x.get() as f64
                + 0.5 + oz * 3., far.y.get() as f64 + 2.6, far.z.get() as f64 + 0.5 - ox * 3.]);
        }
        let in_: Arr<Str> = arr![s!("smith"), s!("baker"), s!("innkeeper"), s!("villager")];
        for k in in_.slice() {
            for q in t.folk().iter() {
                if Job::of(q[7]) != Job::value_of(&k.to_upper_case()) { continue; }
                let home: bool = k.equals(&s!("villager"));
                let p: Arr<i32> = if home { arr![q[0], q[1], q[2]] } else { arr![q[3], q[4], q[5]] };
                if p[1] < 0 { continue; }
                l.put_quiet(cat!("in_", k), arr![p[0] as f64 + 0.5, -1., p[2] as f64 + 0.5, p[0] as f64 + 0.5, p[1] as f64 + 0.8, p[2] as f64 + 0.5]);
                break;
            }
        }
        l
    }
    /// A place in the same room from which most of it can be seen: x, y of the feet, z and the point to look at.
    pub fn corner(g: &Ref<Game>, x: f64, y: f64, z: f64) -> Arr<f64> {
        let q: Deque<Arr<i32>> = Deque::new();
        let seen: Set<i64> = Set::new();
        let Y: i32 = y.floor() as i32;
        let mut far: Arr<i32> = Arr::NULL;
        let mut best: f64 = -1.;
        let mut sx: f64 = 0.;
        let mut sz: f64 = 0.;
        let mut n: i32 = 0;
        let mut s: Arr<i32> = Arr::NULL;
        {
            let mut r: i32 = 0;
            while r < 4 && s.is_null() {
                {
                    let mut i: i32 = -r;
                    while i <= r && s.is_null() {
                        {
                            let mut k: i32 = -r;
                            while k <= r && s.is_null() {
                                if RealmTest::open(g, x.floor() as i32 + i, Y, z.floor() as i32 + k) { s = arr![x.floor() as i32 + i, z.floor() as i32 + k]; }
                                k += 1;
                            }
                        }
                        i += 1;
                    }
                }
                r += 1;
            }
        }
        if s.is_null() { return Arr::NULL; }
        q.add(s.clone());
        seen.add(Settle::key(s[0], s[1]));
        while !q.is_empty() && n < 400 {
            let c: Arr<i32> = q.poll();
            n += 1;
            sx += c[0] as f64 + 0.5;
            sz += c[1] as f64 + 0.5;
            let d: f64 = hypot((c[0] - s[0]) as f64, (c[1] - s[1]) as f64);
            if d > best {
                best = d;
                far = c.clone();
            }
            for o in arr![arr![1, 0], arr![-1, 0], arr![0, 1], arr![0, -1]].iter() {
                let a: i32 = c[0] + o[0];
                let b: i32 = c[1] + o[1];
                if RealmTest::open(g, a, Y, b) && RealmTest::roof(g, a, Y, b) && seen.add(Settle::key(a, b)) { q.add(arr![a, b]); }
            }
        }
        arr![far[0] as f64 + 0.5, Y as f64, far[1] as f64 + 0.5, sx / n as f64 + (sx / n as f64 - far[0] as f64 - 0.5) * 0.8, Y as f64 + 0.7, sz / n as f64
            + (sz / n as f64 - far[1] as f64 - 0.5) * 0.8]
    }
    pub fn roof(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        for i in 2..9 {
            if g.world.peek().solid_at(x as f64 + 0.5, (y + i) as f64 + 0.5, z as f64 + 0.5) { return true; }
        }
        false
    }
    pub fn open(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        g.world.peek().get(x, y, z) & 255 != Blocks::DOOR && !g.world.peek().solid_at(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5)
            && !g.world.peek().solid_at(x as f64 + 0.5, y as f64 + 1.5, z as f64 + 0.5)
    }
    pub fn put(g: &Ref<Game>, p: &Arr<i32>, v: i32) { g.world.get().set(p[0], p[1], p[2], v, 0); }
    pub fn door(g: &Ref<Game>, x: i32, y: i32, z: i32) { g.harvest.door(x, y, z); }
    pub fn dwellers(g: &Ref<Game>, d: &Ref<Dungeon>) -> i64 { (g.mobs.clone().filter(|m: &Ref<Mob>| m.den.get() == *d && !m.dead()).size() as i64) }
}

#[derive(Default)]
#[repr(C)]
pub struct Found {
    pub id: Str,
    pub name: Str,
    pub about: Str,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub far: f64,
}
impl rt::Obj for Found {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 472, name: "hp.RealmTest$Found", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.id, &o.id) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.about, &o.about) && rt::Key::same(&self.x, &o.x)
            && rt::Key::same(&self.y, &o.y) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.far, &o.far))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.id)),
            rt::Key::hash(&self.name)), rt::Key::hash(&self.about)), rt::Key::hash(&self.x)), rt::Key::hash(&self.y)), rt::Key::hash(&self.z)),
            rt::Key::hash(&self.far)))
    }
}
#[allow(dead_code)]
impl Found {
    pub fn new(id: &Str, name: &Str, about: &Str, x: f64, y: f64, z: f64, far: f64) -> Ref<Found> {
        Ref::new(Found { id: id.clone(), name: name.clone(), about: about.clone(), x, y, z, far })
    }
}

