#[allow(unused_imports)]
use crate::prelude::*;

/// Plans a whole village: a square with a centrepiece and market stalls, the main hall, streets that follow the land,
/// and houses with their doors to the street. Every village has a smith, a farmer, an enchanter and an inn or a market;
/// what else is there differs from place to place.
#[derive(Default)]
#[repr(C)]
pub struct Town {
    // ------------------------------------------------------------ the full plan
    // One building where it stands. x and z are the ground in front of its door, y is the floor level.
    /// What the people here are afraid of, and the walls they built because of it.
    pub foe: Fin<actor::Kind>,
    /// The way to where they live, as an angle from east over south.
    pub lair: Fin<f64>,
    pub ward: Var<Ref<Ward>>,
    /// Where chimneys smoke.
    pub smoke: Fin<List<Arr<f64>>>,
    pub ruler: Var<Str>,
    pub site: Fin<Ref<Site>>,
    pub lots: Fin<List<Ref<Lot>>>,
    /// Good places to stand and talk.
    pub spots: Fin<List<Arr<f64>>>,
    pub plaza: Fin<i32>,
    pub g: Fin<Ref<Gen>>,
    pub f: Fin<Ref<gen_::Feature>>,
    pub r: Fin<Random>,
    pub draw: Fin<Ref<Houses>>,
    pub road: Fin<List<Arr<f64>>>,
    pub streets: Fin<List<List<Arr<f64>>>>,
    pub fields: Fin<List<Arr<i32>>>,
    pub land: Fin<Map<i64, Arr<f64>>>,
    pub c: Fin<Ref<gen_::Col>>,
    pub field_work: Fin<List<Arr<i32>>>,
    /// Null in worlds of older versions.
    pub realm: Fin<Ref<Realm>>,
    /// The points of the road by squares of 16 m, for quick questions.
    pub road_at: Fin<Map<i64, List<Arr<f64>>>>,
    pub paths: Fin<List<Arr<f64>>>,
    /// Do humans and lizard folk live here side by side?
    pub mixed: Var<bool>,
    /// Turning a plan copies every block of it, and a house is tried in many places.
    pub turning: Var<Ref<houses::Plan>>,
    pub turns: Var<Arr<Ref<houses::Plan>>>,
    /// The roads that lead out through the gates.
    pub gateways: Fin<List<Arr<f64>>>,
    pub chairs: Var<List<Arr<i32>>>,
    pub chair_t: Var<f64>,
}
impl rt::Obj for Town {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 407, name: "hp.Town", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.foe, to);
        rt::cycles::see(&self.ward, to);
        rt::cycles::see(&self.smoke, to);
        rt::cycles::see(&self.site, to);
        rt::cycles::see(&self.lots, to);
        rt::cycles::see(&self.spots, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.draw, to);
        rt::cycles::see(&self.road, to);
        rt::cycles::see(&self.streets, to);
        rt::cycles::see(&self.fields, to);
        rt::cycles::see(&self.land, to);
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.field_work, to);
        rt::cycles::see(&self.realm, to);
        rt::cycles::see(&self.road_at, to);
        rt::cycles::see(&self.paths, to);
        rt::cycles::see(&self.turning, to);
        rt::cycles::see(&self.turns, to);
        rt::cycles::see(&self.gateways, to);
        rt::cycles::see(&self.chairs, to);
    }
}
/// What all of `Town` share.
#[derive(Default)]
pub struct TownStatics {
    pub FIRST: Fin<Arr<Str>>,
    pub LAST: Fin<Arr<Str>>,
    pub FOLK: Fin<Arr<Str>>,
    pub QUARTERS: Fin<Arr<Str>>,
    pub TIERS: Fin<Arr<Str>>,
    // ------------------------------------------------------------ fields, lamps, paths
    pub CROP: Fin<Arr<i32>>,
}
static TOWN_STATICS: rt::shared::Statics<TownStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Town {
    /// The size of a large town: districts inside ring roads, seventy houses and more.
    pub const LARGE: i32 = 3;
    #[inline]
    pub fn st() -> &'static TownStatics { TOWN_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TownStatics) {
        Fin::init(&st.FIRST, arr![s!("Amber"), s!("Alder"), s!("Ash"), s!("Bell"), s!("Bramble"), s!("Briar"), s!("Clay"), s!("Cloud"), s!("Copper"),
            s!("Crow"), s!("Dawn"), s!("Dove"), s!("Elm"), s!("Ember"), s!("Fern"), s!("Fox"), s!("Frost"), s!("Gold"), s!("Hazel"), s!("Heron"), s!("Honey"),
            s!("Lark"), s!("Lantern"), s!("Maple"), s!("Mill"), s!("Moon"), s!("Moss"), s!("Oak"), s!("Otter"), s!("Pearl"), s!("Plum"), s!("Raven"),
            s!("Reed"), s!("Rose"), s!("Rowan"), s!("Silver"), s!("Star"), s!("Stone"), s!("Swan"), s!("Thistle"), s!("Willow"), s!("Winter"), s!("Wren"),
            s!("Yarrow")]);
        Fin::init(&st.LAST, arr![s!("bury"), s!("brook"), s!("bridge"), s!("cross"), s!("dell"), s!("fall"), s!("field"), s!("ford"), s!("gate"), s!("glen"),
            s!("haven"), s!("hollow"), s!("holm"), s!("march"), s!("mere"), s!("mill"), s!("mouth"), s!("rest"), s!("stead"), s!("ton"), s!("vale"),
            s!("watch"), s!("well"), s!("wick")]);
        Fin::init(&st.FOLK, arr![s!("Greenwake"), s!("Starfall"), s!("Thornwatch"), s!("Ashenveil"), s!("Blackharbor"), s!("Frostbell")]);
        Fin::init(&st.QUARTERS, arr![s!("Market"), s!("Upper Ward"), s!("Temple Rise"), s!("Foundry"), s!("Farm Belt"), s!("Green"), s!("Fields"),
            s!("Craft Row")]);
        Fin::init(&st.TIERS, arr![s!("Hamlet"), s!("Village"), s!("Town"), s!("Large town")]);
        Fin::init(&st.CROP, arr![Props::WHEAT, Props::WHEAT, Props::CABBAGE, Props::PUMPKIN, Props::CARROT, Props::GRAPES]);
    }
    /// A town that build/town.rs has planned, from what Town.numbers says there.
    pub fn new_4(g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) -> Ref<Town> {
        let it = Ref::<Town>::alloc(); it.construct_4(g, s, f, n); it
    }
    pub fn construct_4(&self, g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>, n: &Ref<core::Numbers>) {
        Fin::init(&self.smoke, List::new());
        Fin::init(&self.lots, List::new());
        Fin::init(&self.spots, List::new());
        Fin::init(&self.road, List::new());
        Fin::init(&self.streets, List::new());
        Fin::init(&self.fields, List::new());
        Fin::init(&self.land, Map::new());
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.field_work, List::new());
        Fin::init(&self.road_at, Map::new());
        Fin::init(&self.paths, List::new());
        Fin::init(&self.gateways, List::new());
        self.chair_t.set(-1e9);
        Fin::init(&self.g, g.clone());
        Fin::init(&self.site, s.clone());
        Fin::init(&self.f, f.clone());
        Fin::init(&self.r, Random::NULL);
        Fin::init(&self.draw, Ref::NULL);
        Fin::init(&self.plaza, if g.S.realms.get() { arr![8, 11, 13, 17][s.size.get()] } else { 10 + s.size.get() });
        f.town.set(me(self));
        Fin::init(&self.foe, s.foe.get());
        s.y.set(n.i());
        Fin::init(&self.lair, n.d());
        self.mixed.set(n.i() != 0);
        for k in (1..=n.i()).rev() {
            let l: Ref<Lot> = Lot::new();
            l.p.set(houses::Plan::new());
            l.p.peek().job.set(Job::of(n.i()));
            l.scaly.set(n.i());
            l.x.set(n.i());
            l.y.set(n.i());
            l.z.set(n.i());
            l.x0.set(n.i());
            l.z0.set(n.i());
            l.x1.set(n.i());
            l.z1.set(n.i());
            for i in (1..=n.i()).rev() { l.p.peek().beds.add(n.set_i(4)); }
            self.lots.add(l.clone());
        }
        for k in (1..=n.i()).rev() { self.spots.add(n.set_d(3)); }
        for k in (1..=n.i()).rev() { self.smoke.add(n.set_d(3)); }
        let level: i32 = n.i();
        self.ward.set(if level < 0 { Ref::NULL } else { Ward::new(&me(self), level, n) });
        Fin::init(&self.realm, if g.S.realms.get() { Realm::new(n.i(), n.i(), &Town::rows(n, 3), &Town::rows(n, 4)) } else { Ref::NULL });
    }
    /// build/town.rs does the same: change both.
    pub fn new(g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) -> Ref<Town> {
        let it = Ref::<Town>::alloc(); it.construct(g, s, f); it
    }
    pub fn construct(&self, g: &Ref<Gen>, s: &Ref<Site>, f: &Ref<gen_::Feature>) {
        Fin::init(&self.smoke, List::new());
        Fin::init(&self.lots, List::new());
        Fin::init(&self.spots, List::new());
        Fin::init(&self.road, List::new());
        Fin::init(&self.streets, List::new());
        Fin::init(&self.fields, List::new());
        Fin::init(&self.land, Map::new());
        Fin::init(&self.c, gen_::Col::new());
        Fin::init(&self.field_work, List::new());
        Fin::init(&self.road_at, Map::new());
        Fin::init(&self.paths, List::new());
        Fin::init(&self.gateways, List::new());
        self.chair_t.set(-1e9);
        Fin::init(&self.realm, Ref::NULL);
        Fin::init(&self.g, g.clone());
        Fin::init(&self.site, s.clone());
        Fin::init(&self.f, f.clone());
        Fin::init(&self.r, Random::new(s.seed.get() as i64));
        Fin::init(&self.draw, Houses::new(s.style.peek(), &self.r, s.state.peek().a.get(), s.state.peek().b.get()));
        Fin::init(&self.plaza, 10 + s.size.get());
        f.x.set(s.x.get());
        f.y.set(s.y.get());
        f.z.set(s.z.get());
        f.town.set(me(self));
        let danger: f64 = g.N.hash(s.x.get(), s.z.get(), 709);
        Fin::init(&self.foe, s.foe.get());
        let den: Ref<dungeon::Site> = g.deep(0, floor_div(s.x.get(), g.spacing()), floor_div(s.z.get(), g.spacing()));
        Fin::init(&self.lair, if den.is_null() { s.lair.get() } else { ((den.z.get() - s.z.get()) as f64).atan2((den.x.get() - s.x.get()) as f64) });
        let level: i32 = max(0, min(2, s.size.get() + (if danger * 7. % 1. < (if s.bio.get() == 7 || s.bio.get() == 8 || s.bio.get() == Gen::BADLANDS
            || s.bio.get() == Gen::MARSH { 0.6 } else { 0.4 }) { 1 } else if danger * 7. % 1. > 0.85 && s.size.get() == 1 { -1 } else { 0 })));
        let mid: Ref<houses::Plan> = self.draw.centre(if s.style.get() == Houses::st().BLOSSOM { self.r.next_int_below(3)
            + 2 } else { self.r.next_int_below(5) });
        let hall: f64 = self.square(&mid);
        let n: i32 = if s.size.get() == Town::LARGE { 6 } else {
            3 + (if s.size.get() > 0 { 1 } else { 0 }) + (if s.size.get() > 1 && self.r.next_boolean() { 1 } else { 0 })
        };
        for i in 0..n {
            self.street(s.x.get() as f64 + 0.5, s.z.get() as f64 + 0.5, hall + 6.2832 * (i + 1) as f64 / (n + 1) as f64 + (self.r.next_double() - 0.5) * 0.35,
                (self.plaza.get() - 1) as f64, (if s.size.get() == Town::LARGE { 122 + self.r.next_int_below(12) } else { 36 + s.size.get() * 17
                + self.r.next_int_below(8) }) as f64);
        }
        if s.size.get() == Town::LARGE {
            self.ring(56.);
            self.ring(102.);
            for i in 0..12 { self.branch(); }
        } else if s.size.get() > 0 {
            {
                let mut i: i32 = 0;
                while i < s.size.get() * 2 + 1 {
                    self.branch();
                    i += 1;
                }
            }
        }
        self.stalls();
        for j in self.people().iter() { self.settle(j); }
        self.staff();
        for l in List::copy_all(&self.lots).iter() {
            if l.p.peek().job.get() == Job::FARMER && !l.p.peek().beds.is_empty() { self.farm(&l, 2 + self.r.next_int_below(2)); }
        }
        if s.size.get() >= 2 { self.manor(); }
        self.share();
        let w: Ref<Ward> = Ward::new_5(&me(self), f, &self.draw, &self.r, level);
        let ways: List<Arr<f64>> = List::copy_all(&self.road);
        for l in self.lots.look() { ways.add(arr![l.x.get() as f64 + 0.5, l.z.get() as f64 + 0.5]); }
        if w.plan(&List::copy_all(&self.streets.sub_list(0, min(n, self.streets.size()))), &ways, &self.fields) {
            self.ward.set(w.clone());
            for q in w.gatehouses().iter() {
                let gl: f64 = hypot(q[2] - q[0], q[3] - q[1]);
                let through: List<Arr<f64>> = List::new();
                {
                    let mut d: f64 = 0.;
                    while d <= gl {
                        through.add(arr![q[0] + (q[2] - q[0]) * d / gl, q[1] + (q[3] - q[1]) * d / gl]);
                        d += 1.4;
                    }
                }
                let mut best: f64 = 1e9;
                let mut to: Arr<f64> = arr![s.x.get() as f64 + 0.5, s.z.get() as f64 + 0.5];
                for p in self.road.look() {
                    let d: f64 = hypot(p[0] - q[0], p[1] - q[1]);
                    if d < best {
                        best = d;
                        to = p.clone();
                    }
                }
                let in_: f64 = hypot(to[0] - q[0], to[1] - q[1]);
                {
                    let mut d: f64 = 0.;
                    while d < in_ {
                        through.add(arr![q[0] + (to[0] - q[0]) * d / in_, q[1] + (to[1] - q[1]) * d / in_]);
                        d += 1.4;
                    }
                }
                self.gateways.add_all(&through);
            }
            w.build();
        }
        self.lamps();
        for l in self.lots.look() {
            f.stamp(g, l.p.peek().b.peek(), l.x.get(), l.y.get(), l.z.get());
            for q in l.p.peek().smoke.look() {
                self.smoke.add(arr![(l.x.get() + q[0]) as f64 + 0.5, (l.y.get() + q[1]) as f64 + 0.8, (l.z.get() + q[2]) as f64 + 0.5]);
            }
        }
        self.paint();
        self.residents();
        self.clear();
    }
    /// Trying this many places per grid cell, the flattest wins.
    pub fn bio_court(b: i32) -> bool { b == 22 || b == 26 }
    /// Blocks of four by four cells may hold one large town, never at their rim, so two never meet.
    pub fn large_cell(g: &Ref<Gen>, gx: i32, gz: i32) -> bool {
        let bx: i32 = floor_div(gx, 4);
        let bz: i32 = floor_div(gz, 4);
        g.S.wilds.get() && g.N.hash(bx, bz, 720) < 0.95 && floor_mod(gx, 4) == (if g.N.hash(bx, bz, 721) < 0.5 { 1 } else { 2 }) && floor_mod(gz,
            4) == (if g.N.hash(bx, bz, 722) < 0.5 { 1 } else { 2 })
    }
    /// The town of a cell. Those that would touch a large town next door give way to it.
    pub fn place(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        if !g.S.wilds.get() { return Town::find(g, gx, gz); }
        if Town::large_cell(g, gx, gz) {
            let s: Ref<Site> = Town::large(g, gx, gz);
            if !s.is_null() { return s; }
        }
        let s: Ref<Site> = Town::find(g, gx, gz);
        if s.is_null() { return Ref::NULL; }
        for i in -1..=1 {
            for j in -1..=1 {
                if (i != 0 || j != 0) && Town::large_cell(g, gx + i, gz + j) {
                    let b: Ref<Site> = g.site(gx + i, gz + j);
                    if !b.is_null() && b.size.get() == Town::LARGE && hypot((b.x.get() - s.x.get()) as f64, (b.z.get() - s.z.get()) as f64) < b.radius.get()
                        + s.radius.get() + 45. { return Ref::NULL; }
                }
            }
        }
        s
    }
    /// The widest piece of gentle, dry land in the middle of the cell, or null.
    pub fn large(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        let C: i32 = g.spacing();
        let R: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 723) * 4e9) as i64 as i32);
        let c: Ref<gen_::Col> = gen_::Col::new();
        let mut score: f64 = 7.;
        let mut X: i32 = 0;
        let mut Z: i32 = 0;
        let mut bio: i32 = 0;
        let mut top: f64 = 0.;
        'l1: for t in 0_i32..44 {
            let x: i32 = ((gx as f64 + 0.22 + 0.56 * R.next()) * C as f64).floor() as i32;
            let z: i32 = ((gz as f64 + 0.22 + 0.56 * R.next()) * C as f64).floor() as i32;
            g.column(x as f64, z as f64, &c);
            if c.h.get() < (Blocks::SEA + 4) as f64 || c.edge.get() < 14. || c.mm.get() > 0.06 { continue; }
            let h: f64 = c.h.get();
            let mut sum: f64 = 0.;
            let b: i32 = c.bio.get();
            let mut wet: i32 = 0;
            for ring in 0_i32..4 {
                for i in 0_i32..8 {
                    let a: f64 = i as f64 * 0.7854 + ring as f64 * 0.39;
                    let d: f64 = arr![20., 62., 105., 150.][ring];
                    g.column(x as f64 + hpcore::exact::cos(a) * d, z as f64 + hpcore::exact::sin(a) * d, &c);
                    if c.h.get() < (Blocks::SEA + 2) as f64 || c.edge.get() < 4. {
                        if ring == 0 { continue 'l1; }
                        wet += 1;
                    } else {
                        let k: f64 = (c.h.get() - h).abs();
                        if ring == 0 && k > 5. { continue 'l1; }
                        sum += k / (8. * (1. + ring as f64 * 0.35));
                    }
                }
            }
            let mut s: f64 = sum * 0.42 + wet as f64 * 0.5;
            if wet > 7 || s >= score { continue; }
            for q in g.chasms_near(x as f64, z as f64, 230.).iter() {
                if hypot(q[0] - x as f64, q[1] - z as f64) < q[2] + 175. { continue 'l1; }
            }
            // a needle of rock slips through so few points: look again, every fourteen metres
            let mut steep: i32 = 0;
            {
                let mut d: f64 = 28.;
                while d < 165. {
                    let n: i32 = (d * 6.283 / 14.) as i32;
                    for i in 0..n {
                        let q: f64 = i as f64 * 6.283 / n as f64;
                        g.column(x as f64 + hpcore::exact::cos(q) * d, z as f64 + hpcore::exact::sin(q) * d, &c);
                        if c.h.get() > h + 7. + d * 0.07 || c.h.get() < h - 9. - d * 0.07 { steep += if d < 90. { 2 } else { 1 }; }
                    }
                    d += 14.;
                }
            }
            if steep > 100 { continue; }
            s += steep as f64 * 0.05;
            if s >= score { continue; }
            score = s;
            X = x;
            Z = z;
            bio = b;
            top = h;
        }
        if score >= 7. { return Ref::NULL; }
        let s: Ref<Site> = Site::new();
        s.x.set(X);
        s.z.set(Z);
        s.y.set((top - 0.5).floor() as i32);
        s.bio.set(bio);
        s.size.set(Town::LARGE);
        s.radius.set(170.);
        s.seed.set((g.N.hash(gx, gz, 704) * 2e9) as i32);
        s.style.set(Houses::style(bio, s.y.get() > Blocks::SEA + 62));
        if Town::bio_court(bio) { s.style.set(Houses::st().COURT.clone()); }
        if s.style.get() == Houses::st().STEPPE || s.style.get() == Houses::st().CAMP { s.style.set(Houses::st().VALE.clone()); }
        Town::settled(g, &s);
        s
    }
    pub fn find(g: &Ref<Gen>, gx: i32, gz: i32) -> Ref<Site> {
        let C: i32 = g.spacing();
        let R: Ref<noise::Rng> = noise::Rng::new((g.N.hash(gx, gz, 700) * 4e9) as i64 as i32);
        let c: Ref<gen_::Col> = gen_::Col::new();
        let mut best: Ref<Site> = Ref::NULL;
        let mut score: f64 = 7.5;
        let tries: i32 = g.S.style.get().villages.get() * (if g.S.frontier.get() { 2 } else { 1 });
        if g.N.hash(gx, gz, 705) > (if g.S.frontier.get() { 0.97 } else { 0.84 }) { return Ref::NULL; }
        {
            let mut t: i32 = 0;
            while t < tries && score > 2.4 {
                'c2: {
                    let x: i32 = ((gx as f64 + 0.14 + 0.72 * R.next()) * C as f64).floor() as i32;
                    let z: i32 = ((gz as f64 + 0.14 + 0.72 * R.next()) * C as f64).floor() as i32;
                    g.column(x as f64, z as f64, &c);
                    if c.h.get() < (Blocks::SEA + 3) as f64 || c.edge.get() < 9. || c.mm.get() > 0.12 { break 'c2; }
                    let h: f64 = c.h.get();
                    let mut rg: f64 = 0.;
                    let mut far: f64 = 0.;
                    let bio: i32 = c.bio.get();
                    let mut wet: i32 = 0;
                    {
                        let mut i: i32 = 0;
                        while i < 8 && rg < 6. {
                            let a: f64 = i as f64 * 0.7854;
                            g.column(x as f64 + hpcore::exact::cos(a) * 18., z as f64 + hpcore::exact::sin(a) * 18., &c);
                            if c.h.get() < Blocks::SEA as f64 + 1.5 { rg = 99.; }
                            rg = max(rg, (c.h.get() - h).abs());
                            i += 1;
                        }
                    }
                    if rg > 5.5 { break 'c2; }
                    for i in 0_i32..8 {
                        let a: f64 = i as f64 * 0.7854 + 0.39;
                        g.column(x as f64 + hpcore::exact::cos(a) * 44., z as f64 + hpcore::exact::sin(a) * 44., &c);
                        if c.h.get() < (Blocks::SEA + 2) as f64 || c.edge.get() < 3. { wet += 1; } else { far += (c.h.get() - h).abs() / 8.; }
                    }
                    let s: f64 = rg + far * 0.55 + wet as f64 * 0.45;
                    if s >= score || wet > 3 { break 'c2; }
                    let mut bad: bool = false;
                    for q in g.chasms_near(x as f64, z as f64, 90.).iter() { bad |= hypot(q[0] - x as f64, q[1] - z as f64) < q[2] + 60.; }
                    if bad { break 'c2; }
                    // craters and the pools of floating islands keep away from villages themselves
                    score = s;
                    best = Site::new();
                    best.x.set(x);
                    best.z.set(z);
                    best.y.set((h - 0.5).floor() as i32);
                    best.bio.set(bio);
                }
                t += 1;
            }
        }
        if best.is_null() { return Ref::NULL; }
        let k: f64 = g.N.hash(gx, gz, 703);
        best.size.set(if score > 5.5 { 0 } else if k < 0.12 { 0 } else if k < 0.52 { 1 } else { 2 });
        best.radius.set((64 + best.size.get() * 18) as f64);
        best.seed.set((g.N.hash(gx, gz, 704) * 2e9) as i32);
        best.style.set(Houses::style(best.bio.get(), best.y.get() > Blocks::SEA + 62));
        if g.S.frontier.get() {
            if k < 0.19 {
                best.style.set(Houses::st().CAMP.clone());
                best.size.set(0);
                best.radius.set(64.);
            } else if k > 0.80 || Town::bio_court(best.bio.get()) { best.style.set(Houses::st().COURT.clone()); }
        }
        Town::settled(g, &best);
        best
    }
    /// The same place as Rust found it: Site.numbers in build/sites.rs.
    pub fn read(g: &Ref<Gen>, n: &Ref<core::Numbers>) -> Ref<Site> {
        let s: Ref<Site> = Site::new();
        s.x.set(n.i());
        s.y.set(n.i());
        s.z.set(n.i());
        s.size.set(n.i());
        s.bio.set(n.i());
        s.radius.set(n.d());
        s.seed.set(n.i());
        s.style.set(Houses::st().ALL[n.i()].clone());
        s.foe.set(actor::Kind::values()[n.i()]);
        s.lair.set(n.d());
        s.folk.set(n.i());
        s.state.set(g.S.planet.state(s.x.get() as f64, s.z.get() as f64, &Arr::NULL));
        s.name.set(Town::name(s.seed.get()));
        s
    }
    /// Its state, its name and who troubles it.
    pub fn settled(g: &Ref<Gen>, best: &Ref<Site>) {
        best.state.set(g.S.planet.state(best.x.get() as f64, best.z.get() as f64, &Arr::NULL));
        best.name.set(Town::name(best.seed.get()));
        let danger: f64 = g.N.hash(best.x.get(), best.z.get(), 709);
        best.foe.set(match best.bio.get() {
            7 | 8 | 9 => { if danger < 0.6 { actor::Kind::WOLF } else { actor::Kind::BONELING } }
            4 | Gen::BADLANDS => { if danger < 0.5 { actor::Kind::BONELING } else { actor::Kind::GRUK } }
            Gen::MARSH | Gen::ELDER | 1 | 6 => { if danger < 0.5 { actor::Kind::GLOB } else { actor::Kind::BONELING } }
            _ => { if danger < 0.7 { actor::Kind::GRUK } else { actor::Kind::BONELING } }
        });
        best.lair.set(g.N.hash(best.x.get(), best.z.get(), 710) * PI * 2.);
    }
    pub fn name(s: i32) -> Str {
        let r: Random = Random::new(s as i64);
        r.next_int();
        cat!(Town::st().FIRST[r.next_int_below(Town::st().FIRST.len())].clone(), Town::st().LAST[r.next_int_below(Town::st().LAST.len())].clone())
    }
    pub fn gen_(&self) -> Ref<Gen> { self.g.clone() }
    /// Everybody here has a name of their own.
    pub fn name_2(&self, n: &Arr<i32>, i: i32) -> Str {
        let s: Str = self.called(n, i);
        if n[i + 8] >> 20 > 0 { Lizard::name(self.site.seed.get(), n[i] * 3 + n[i + 2], true, &s) } else if Job::of(n[i
            + 7]) == Job::RULER { cat!(self.title(Mob::lady(Job::RULER, n[i + 8])), " ", s) } else { s.clone() }
    }
    /// What the ruler of such a town is called.
    pub fn title(&self, lady: bool) -> Str {
        let s: Ref<houses::Style> = self.site.style.get();
        if s == Houses::st().HILL { if lady { s!("Countess") } else { s!("Count") } } else if s == Houses::st().PINE { s!("Jarl") } else if s == Houses::st().DESERT { s!("Vizier") } else if s == Houses::st().BLOSSOM { if lady { s!("Princess") } else { s!("Prince") } } else if s == Houses::st().FEN { s!("Reeve") } else if s == Houses::st().STEPPE { if lady { s!("Khatun") } else { s!("Khan") } } else if s == Houses::st().GROVE { s!("Warden") } else if lady { s!("Lady") } else { s!("Lord") }
    }
    /// Who rules here, or "" in small places without a manor.
    pub fn ruler(&self) -> Str {
        if self.ruler.peek().is_null() {
            let mut s: Str = s!("");
            for n in self.f.npcs.look() {
                if Job::of(n[7]) == Job::RULER { s = self.name_2(n, 0); }
            }
            self.ruler.set(s.clone());
        }
        self.ruler.get()
    }
    /// Everybody who lives here, as in Chunk.npcs.
    pub fn folk(&self) -> List<Arr<i32>> { self.f.npcs.clone() }
    /// The door of the house this bed stands in, or null.
    pub fn door(&self, bx: i32, bz: i32) -> Arr<f64> {
        for l in self.lots.look() {
            if bx >= l.x0.get() && bx <= l.x1.get() && bz >= l.z0.get() && bz <= l.z1.get() { return arr![l.x.get() as f64 + 0.5, l.y.get() as f64,
                l.z.get() as f64 + 0.5]; }
        }
        Arr::NULL
    }
    pub fn called(&self, n: &Arr<i32>, i: i32) -> Str {
        let mut at: i32 = 0;
        for q in self.f.npcs.look() {
            if q[0] == n[i] && q[1] == n[i + 1] && q[2] == n[i + 2] { break; }
            at += 1;
        }
        let N: i32 = Mob::st().NAMES.len();
        let step: i32 = arr![7, 11, 13, 17, 19, 23][floor_mod(self.site.seed.get(), 6)];
        cat!(Mob::st().NAMES[floor_mod(self.site.seed.get() / 7 + at * step, N)].clone(), if at < N { s!("") } else { cat!(" ",
            if at / N == 1 { s!("the Younger") } else { s!("the Third") }) })
    }
    /// Several of the town's enemy.
    pub fn many(&self) -> Str {
        match self.foe.get() {
            actor::Kind::WOLF => { s!("Wolves") }
            actor::Kind::BONELING => { s!("Bonelings") }
            actor::Kind::GLOB => { s!("Globs") }
            _ => { s!("Gruks") }
        }
    }
    /// What people here tell about their walls, their enemy and their past.
    pub fn tale(&self, n: i32) -> Str {
        let way: Str = Watch::of(self.lair.get());
        let wall: Str = if self.ward.peek().is_null() { s!("watch") } else if self.ward.peek().level.get() == 2 { s!("wall") } else if self.ward.peek().level.get() == 1 { s!("palisade") } else { s!("fence") };
        let q: Random = Random::new(self.site.x.get() as i64 * 73 ^ self.site.z.get() as i64 * 19);
        let who: Str = Mob::st().NAMES[q.next_int_below(Mob::st().NAMES.len())].clone();
        let years: i32 = 40 + q.next_int_below(300);
        let why: Arr<Str> = match self.foe.get() {
            actor::Kind::WOLF => {
                arr![cat!("When the deer move on, the wolves in the ", way, " come for our sheep. Hunger, not spite."), cat!("Leave the deer in the ", way,
                    " alone. A fed wolf stays away from the ", wall, "."), cat!("Hear them in the ", way, "? A thin winter for wolves is a bad one for us.")]
            }
            actor::Kind::BONELING => {
                arr![cat!("There was a battle in the ", way, " once. Nobody buried the dead, so now they walk."), cat!("The bonelings come from the ", way,
                    ". They still think the war is on."), s!("They want nothing from us. They only follow their last order, the poor things.")]
            }
            actor::Kind::GLOB => {
                arr![cat!("Globs love warmth. Every lamp we light calls them up from the ", way, "."), cat!("The wet ground in the ", way,
                    " breeds globs. Dry feet, safe feet."), cat!("A glob is only hungry water. The ", wall, " keeps the water out.")]
            }
            _ => {
                arr![cat!("The gruks in the ", way, " plant nothing, so they come for our grain."),
                    s!("One gruk is a thief. Five are a raid. Count before you draw."), cat!("Their chief in the ", way, " wants this ", wall,
                    " down. It has held so far.")]
            }
        };
        let past: Arr<Str> = arr![cat!(who, " drove in the first post here ", years, " years ago. The ", wall, " came after the first raid."),
            s!("The gates close at dusk. Knock, and the guards let you in."), s!("If the bell rings, get indoors, or draw a blade and come to the gate.")];
        if floor_mod(n, 2) == 0 { why[floor_mod(n / 2, 3)].clone() } else { past[floor_mod(n / 2, 3)].clone() }
    }
    pub fn rows(n: &Ref<core::Numbers>, wide: i32) -> List<Arr<i32>> {
        let l: List<Arr<i32>> = List::new();
        for k in (1..=n.i()).rev() { l.add(n.set_i(wide)); }
        l
    }
    pub fn at(&self, x: i32, z: i32) -> Arr<f64> {
        self.land.compute_if_absent(Settle::key(x, z), |&k: &i64| {
            let k = Some(k);
            self.g.column(x as f64 + 0.5, z as f64 + 0.5, &self.c);
            return arr![self.c.h.get(), self.c.edge.get()];
        })
    }
    pub fn h(&self, x: f64, z: f64) -> f64 { self.at(x.floor() as i32, z.floor() as i32)[0] }
    pub fn floor(&self, x: f64, z: f64) -> i32 { (self.h(x, z) - 0.5).floor() as i32 + 1 }
    /// The trades of this village, most needed first.
    pub fn people(&self) -> List<Job> {
        let l: List<Job> = List::copy_all(&List::of([Job::SMITH, Job::ENCHANTER, Job::FARMER]));
        if self.site.size.get() > 0 { l.insert(2, Job::INNKEEPER); }
        if self.site.style.get() == Houses::st().FEN && self.r.next_boolean() { l.add(Job::FISHER); }
        if self.site.style.get() == Houses::st().HILL && self.r.next_boolean() { l.add(Job::MINER); }
        l.insert(1, Job::GUARD);
        if self.g.S.wilds.get() && !self.lots.clone().any_match(|q: &Ref<Lot>| q.p.peek().job.get() == Job::MERCHANT) { l.insert(0, Job::MERCHANT); }
        // no room for the stall by the square
        let useful: List<Job> = Job::of_2(1, &self.r);
        let pretty: List<Job> = Job::of_2(2, &self.r);
        let mut a: i32 = 2 + self.site.size.get() * 3;
        let mut b: i32 = 1 + self.site.size.get() * 2;
        let mut homes: i32 = 2 + self.site.size.get() * 4;
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        while a + b + homes > 0 {
            let q: i32 = self.r.next_int_below(a + b + homes);
            if q < a {
                a -= 1;
                if i < useful.size() {
                    let j: Job = useful.get(rt::num::inc(&mut i));
                    if !l.contains(&j) { l.add(j); }
                }
            } else if q < a + b {
                b -= 1;
                if k < pretty.size() { l.add(pretty.get(rt::num::inc(&mut k))); }
            } else {
                l.add(Job::VILLAGER);
                homes -= 1;
            }
        }
        if self.site.size.get() > 0 && self.r.next_boolean() { l.add(Job::FARMER); }
        if self.site.size.get() == Town::LARGE {
            // every trade there is, the busy ones more than once, and streets of homes
            for j in Job::of_2(1, &self.r).iter() {
                if !l.contains(&j) { l.add(j); }
            }
            for j in Job::of_2(2, &self.r).iter() {
                if !l.contains(&j) { l.add(j); }
            }
            l.add_all(&List::of([Job::INNKEEPER, Job::SMITH, Job::GUARD, Job::BAKER, Job::TAILOR, Job::GUARD, Job::CARPENTER, Job::MASON, Job::INNKEEPER,
                Job::HERBALIST, Job::GUARD, Job::FARMER, Job::FARMER]));
            let families: i32 = 42 + self.r.next_int_below(14);
            for q in 0..families { l.insert(min(l.size(), 12 + self.r.next_int_below(l.size())), Job::VILLAGER); }
        }
        l
    }
    // ------------------------------------------------------------ square and streets
    pub fn overlaps(&self, x0: i32, z0: i32, x1: i32, z1: i32, street: f64) -> bool {
        for l in self.lots.look() {
            if x0 <= l.x1.get() && x1 >= l.x0.get() && z0 <= l.z1.get() && z1 >= l.z0.get() { return true; }
        }
        for q in self.fields.look() {
            if x0 <= q[2] + 1 && x1 >= q[0] - 1 && z0 <= q[3] + 1 && z1 >= q[1] - 1 { return true; }
        }
        let m: i32 = street.ceil() as i32;
        for i in x0 - m >> 4..=x1 + 1 + m >> 4 {
            for k in z0 - m >> 4..=z1 + 1 + m >> 4 {
                let l: List<Arr<f64>> = self.road_at.get(&Settle::key(i, k));
                if !l.is_null() {
                    for p in l.look() {
                        let dx: f64 = max(0., max(x0 as f64 - p[0], p[0] - x1 as f64 - 1.));
                        let dz: f64 = max(0., max(z0 as f64 - p[1], p[1] - z1 as f64 - 1.));
                        if dx * dx + dz * dz < street * street { return true; }
                    }
                }
            }
        }
        false
    }
    pub fn pave(&self, l: &List<Arr<f64>>) {
        if l.size() <= 5 { return; }
        self.streets.add(l.clone());
        self.road.add_all(l);
        for p in l.iter() {
            self.road_at.compute_if_absent(Settle::key(p[0].floor() as i32 >> 4, p[1].floor() as i32 >> 4), |&k: &i64| {
                let k = Some(k);
                List::new()
            }).add(p.clone());
        }
    }
    /// Puts a building down when the ground allows it: dry, not too uneven, nothing in the way.
    pub fn fit(&self, p: &Ref<houses::Plan>, x: i32, z: i32, relief: f64, street: f64) -> Ref<Lot> {
        let l: Ref<Lot> = Lot::new();
        l.p.set(p.clone());
        l.x.set(x);
        l.z.set(z);
        l.x0.set(x + p.x0.get() - 1);
        l.x1.set(x + p.x1.get() + 1);
        l.z0.set(z + p.z0.get() - 1);
        l.z1.set(z + p.z1.get() + 1);
        if self.overlaps(l.x0.get(), l.z0.get(), l.x1.get(), l.z1.get(), street) { return Ref::NULL; }
        let mut lo: f64 = 1e9;
        let mut hi: f64 = -1e9;
        let mut sum: f64 = 0.;
        let mut n: i32 = 0;
        for i in 0..=4 {
            for k in 0..=4 {
                let q: Arr<f64> = self.at(l.x0.get() + (l.x1.get() - l.x0.get()) * i / 4, l.z0.get() + (l.z1.get() - l.z0.get()) * k / 4);
                if q[0] < Blocks::SEA as f64 + 1.2 || q[1] < 5. { return Ref::NULL; }
                lo = min(lo, q[0]);
                hi = max(hi, q[0]);
                sum += q[0];
                n += 1;
            }
        }
        if hi - lo > relief { return Ref::NULL; }
        let want: f64 = self.h(x as f64, z as f64) * 0.55 + sum / n as f64 * 0.45;
        l.y.set((want - 0.5).floor() as i32 + 1);
        if hi > l.y.get() as f64 + 2.6 { l.y.set((hi - 2.6).ceil() as i32); }
        l
    }
    /// Lays out the square and puts the main hall on its best side. Returns the direction of the hall.
    pub fn square(&self, mid: &Ref<houses::Plan>) -> f64 {
        let m: Ref<Lot> = Lot::new();
        m.p.set(mid.clone());
        m.x.set(self.site.x.get());
        m.z.set(self.site.z.get());
        m.x0.set(m.x.get() - 5);
        m.x1.set(m.x.get() + 5);
        m.z0.set(m.z.get() - 5);
        m.z1.set(m.z.get() + 5);
        let mut s: f64 = 0.;
        for i in 0..9 { s += self.h((m.x.get() + (i % 3 - 1) * 4) as f64, (m.z.get() + (i / 3 - 1) * 4) as f64) / 9.; }
        m.y.set((s - 0.5).floor() as i32 + 1);
        self.site.y.set(m.y.get() - 1);
        self.lots.add(m.clone());
        let hall: Ref<houses::Plan> = self.draw.build(Job::ELDER);
        let mut best: Ref<Lot> = Ref::NULL;
        let mut bs: f64 = 1e9;
        let mut side: i32 = 0;
        for t in 0_i32..4 {
            for o in (-4_i32..=4).step_by(4) {
                for far in (0_i32..9).step_by(4) {
                    let dx: i32 = if t == 1 { 1 } else if t == 3 { -1 } else { 0 };
                    let dz: i32 = if t == 0 { -1 } else if t == 2 { 1 } else { 0 };
                    let d: i32 = self.plaza.get() + 3 + far;
                    let l: Ref<Lot> = self.fit(&hall.turned(t), self.site.x.get() + dx * d + (if dx == 0 { o } else { 0 }), self.site.z.get() + dz * d
                        + (if dz == 0 { o } else { 0 }), 99., 0.);
                    if l.is_null() { continue; }
                    let mut lo: f64 = 1e9;
                    let mut hi: f64 = -1e9;
                    for i in 0..9 {
                        let q: f64 = self.h(l.x0.get() as f64 + ((l.x1.get() - l.x0.get()) * (i % 3)) as f64 / 2., l.z0.get() as f64
                            + ((l.z1.get() - l.z0.get()) * (i / 3)) as f64 / 2.);
                        lo = min(lo, q);
                        hi = max(hi, q);
                    }
                    let q: f64 = hi - lo + (l.y.get() - m.y.get()).abs() as f64 * 0.4 + far as f64 * 0.12 + o.abs() as f64 * 0.05;
                    if q < bs {
                        bs = q;
                        best = l.clone();
                        side = t;
                    }
                }
            }
        }
        if !best.is_null() {
            self.lots.add(best.clone());
            self.walk(self.site.x.get() as f64 + 0.5, self.site.z.get() as f64 + 0.5, best.x.get() as f64 + 0.5, best.z.get() as f64 + 0.5);
        }
        arr![-1.5708, 0., 1.5708, 3.1416][side]
    }
    /// A street winds away from a point, following ground that is easy to walk.
    pub fn street(&self, mut x: f64, mut z: f64, a: f64, from: f64, len: f64) {
        let l: List<Arr<f64>> = List::new();
        let mut dir: f64 = a;
        x += hpcore::exact::cos(a) * from;
        z += hpcore::exact::sin(a) * from;
        {
            let mut d: f64 = 0.;
            while d < len {
                l.add(arr![x, z, hpcore::exact::cos(dir), hpcore::exact::sin(dir)]);
                let y: f64 = self.h(x, z);
                let mut bs: f64 = 1e9;
                let mut bd: f64 = dir;
                for k in -3_i32..=3 {
                    let q: f64 = dir + k as f64 * 0.10;
                    let X: f64 = x + hpcore::exact::cos(q) * 6.;
                    let Z: f64 = z + hpcore::exact::sin(q) * 6.;
                    let w: Arr<f64> = self.at(X.floor() as i32, Z.floor() as i32);
                    let mut s: f64 = (w[0] - y).abs() * 0.6 + k.abs() as f64 * 0.05 + (q - a).abs() * 0.30 + (if w[0] < Blocks::SEA as f64 + 1.4
                        || w[1] < 3. { 50 } else { 0 }) as f64 + self.r.next_double() * 0.12;
                    for o in self.lots.look() {
                        if X > (o.x0.get() - 3) as f64 && X < (o.x1.get() + 4) as f64 && Z > (o.z0.get() - 3) as f64 && Z < (o.z1.get()
                            + 4) as f64 { s += 20.; }
                    }
                    if s < bs {
                        bs = s;
                        bd = q;
                    }
                }
                if bs > 12. || (self.h(x + hpcore::exact::cos(bd) * 2., z + hpcore::exact::sin(bd) * 2.) - y).abs() > 2.2 { break; }
                dir = bd;
                x += hpcore::exact::cos(dir) * 2.;
                z += hpcore::exact::sin(dir) * 2.;
                d += 2.;
            }
        }
        self.pave(&l);
    }
    /// A road around the middle that ties the main streets together. It leaves out what is wet, steep or built on.
    pub fn ring(&self, R: f64) {
        let mut l: List<Arr<f64>> = List::new();
        let wob: f64 = self.r.next_double() * 6.28;
        let mut y0: f64 = -1.;
        let n: i32 = (R * 2. * PI / 2.) as i32;
        for i in 0_i32..=n {
            let a: f64 = (i * 2) as f64 * PI / n as f64;
            let q: f64 = R * (1. + 0.07 * hpcore::exact::sin(a * 3. + wob) + 0.04 * hpcore::exact::sin(a * 5. - wob));
            let x: f64 = self.site.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * q;
            let z: f64 = self.site.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * q;
            let w: Arr<f64> = self.at(x.floor() as i32, z.floor() as i32);
            let mut bad: bool = w[0] < Blocks::SEA as f64 + 1.4 || w[1] < 3. || y0 >= 0. && (w[0] - y0).abs() > 2.2;
            for o in self.lots.look() {
                bad |= x > (o.x0.get() - 3) as f64 && x < (o.x1.get() + 4) as f64 && z > (o.z0.get() - 3) as f64 && z < (o.z1.get() + 4) as f64;
            }
            y0 = w[0];
            if bad || l.size() >= 34 {
                self.pave(&l);
                let e: Arr<f64> = if l.is_empty() { Arr::NULL } else { l.get(l.size() - 1) };
                l = List::new();
                if bad { continue; }
                if !e.is_null() { l.add(e.clone()); }
            }
            l.add(arr![x, z, -hpcore::exact::sin(a), hpcore::exact::cos(a)]);
        }
        self.pave(&l);
    }
    pub fn branch(&self) {
        if self.streets.is_empty() { return; }
        let s: List<Arr<f64>> = self.streets.get(self.r.next_int_below(if self.site.size.get() == Town::LARGE { self.streets.size() } else { min(5,
            self.streets.size()) }));
        let p: Arr<f64> = s.get(s.size() / 2 + self.r.next_int_below(max(1, s.size() / 4)));
        self.street(p[0], p[1], p[3].atan2(p[2]) + (if self.r.next_boolean() { 1.35 } else { -1.35 }), 2., (24 + self.r.next_int_below(12)) as f64);
    }
    /// A short straight way between two points.
    pub fn walk(&self, x0: f64, z0: f64, x1: f64, z1: f64) {
        let d: f64 = hypot(x1 - x0, z1 - z0);
        {
            let mut t: f64 = 0.;
            while t <= d {
                self.paths.add(arr![x0 + (x1 - x0) * t / d, z0 + (z1 - z0) * t / d]);
                t += 1.5;
            }
        }
    }
    // ------------------------------------------------------------ houses along the streets
    pub fn settle(&self, j: Job) {
        let p: Ref<houses::Plan> = if j == Job::GUARD {
            if self.site.size.get() == 0 { self.draw.build(j) } else { self.draw.barracks(if self.site.size.get() == 1 { 4 } else { 6 }) }
        } else { self.draw.build(j) };
        let mut l: Ref<Lot> = Ref::NULL;
        let out: bool = j == Job::FARMER || j == Job::MILLER;
        let deep: bool = j == Job::ENCHANTER || j == Job::STARGAZER || j == Job::GUARD;
        {
            let mut pass: i32 = 0;
            while pass < 2 && l.is_null() {
                let o: List<i32> = List::new();
                {
                    let mut i: i32 = 0;
                    while i < self.streets.size() {
                        o.add(i);
                        i += 1;
                    }
                }
                o.shuffle(&self.r);
                let mut most: i32 = 0;
                for s in self.streets.look() { most = max(most, s.size()); }
                'l3: for t in 0..most {
                    for i in o.iter() {
                        let s: List<Arr<f64>> = self.streets.get(i);
                        let k: i32 = if out { s.size() - 1 - t } else if deep { (t + s.size() / 2) % s.size() } else { t };
                        if t >= s.size() { continue; }
                        for e in 0..2 {
                            l = self.beside(&p, &s.get(k), if (e == 0) == (i % 2 == 0) { 1 } else { -1 }, if pass == 0 { 2.4 } else { 3.8 });
                            if !l.is_null() { break 'l3; }
                        }
                    }
                }
                pass += 1;
            }
        }
        // no street has room: anywhere near the village will do, with a way of its own
        {
            let mut k: i32 = 0;
            while k < 260 && l.is_null() {
                let a: f64 = self.r.next_double() * 6.2832;
                let d: f64 = (self.plaza.get() + 8) as f64 + self.r.next_double() * (if k < 160 { self.site.radius.get() - self.plaza.get() as f64 - 18. } else { self.site.radius.get() });
                let x: i32 = (self.site.x.get() as f64 + hpcore::exact::cos(a) * d) as i32;
                let z: i32 = (self.site.z.get() as f64 + hpcore::exact::sin(a) * d) as i32;
                l = self.fit(&self.turn(&p, self.r.next_int_below(4)), x, z, if k < 100 { 3. } else { 5.5 }, 2.4);
                k += 1;
            }
        }
        if l.is_null() { return; }
        self.lots.add(l.clone());
        let mut best: f64 = 1e9;
        let mut to: Arr<f64> = arr![self.site.x.get() as f64 + 0.5, self.site.z.get() as f64 + 0.5];
        for q in self.road.look() {
            let d: f64 = hypot(q[0] - l.x.get() as f64 - 0.5, q[1] - l.z.get() as f64 - 0.5);
            if d < best {
                best = d;
                to = q.clone();
            }
        }
        self.walk(l.x.get() as f64 + 0.5, l.z.get() as f64 + 0.5, to[0], to[1]);
    }
    /// The house of the ruler: as close to the square as the ground allows. It comes last and rolls its own dice, so that the rest of the town stays as it was.
    pub fn manor(&self) {
        let p: Ref<houses::Plan> = Houses::new(self.site.style.peek(), &Random::new(self.site.seed.get() as i64 * 31 + 7), self.site.state.peek().a.get(),
            self.site.state.peek().b.get()).build(Job::RULER);
        let q: Arr<Ref<houses::Plan>> = Arr::<Ref<houses::Plan>>::new(4);
        for t in 0..4 { q.set(t, p.turned(t)); }
        let mut l: Ref<Lot> = Ref::NULL;
        {
            let mut pass: i32 = 0;
            while pass < 3 && l.is_null() {
                {
                    let mut d: f64 = (self.plaza.get() + 14) as f64;
                    while d < self.site.radius.get() - 8. + (pass * 6) as f64 && l.is_null() {
                        {
                            let mut i: i32 = 0;
                            while i < 40 && l.is_null() {
                                let a: f64 = i as f64 * 0.15708 + (self.site.seed.get() % 7) as f64;
                                let nx: f64 = hpcore::exact::cos(a);
                                let nz: f64 = hpcore::exact::sin(a);
                                let t: i32 = if nx.abs() > nz.abs() { if nx > 0. { 1 } else { 3 } } else if nz > 0. { 2 } else { 0 };
                                l = self.fit(&q[t], (self.site.x.get() as f64 + nx * d).floor() as i32, (self.site.z.get() as f64 + nz * d).floor() as i32,
                                    if pass == 0 { 2.8 } else { (if pass == 1 { 4 } else { 6 }) as f64 }, 1.9);
                                i += 1;
                            }
                        }
                        d += 2.5;
                    }
                }
                pass += 1;
            }
        }
        if l.is_null() { return; }
        self.lots.add(l.clone());
        let mut best: f64 = 1e9;
        let mut to: Arr<f64> = arr![self.site.x.get() as f64 + 0.5, self.site.z.get() as f64 + 0.5];
        for o in self.road.look() {
            let e: f64 = hypot(o[0] - l.x.get() as f64 - 0.5, o[1] - l.z.get() as f64 - 0.5);
            if e < best {
                best = e;
                to = o.clone();
            }
        }
        self.walk(l.x.get() as f64 + 0.5, l.z.get() as f64 + 0.5, to[0], to[1]);
    }
    /// In two towns of five some of the houses belong to lizard folk, first of all where their old trades are needed. Their doors are higher.
    pub fn share(&self) {
        self.mixed.set(self.g.N.hash(self.site.x.get(), self.site.z.get(), 711) < 0.42);
        if !self.mixed.get() { return; }
        let mut homes: i32 = 0;
        let most: i32 = 2 + self.site.size.get() * 2;
        let q: Random = Random::new(self.site.seed.get() as i64 * 17 + 3);
        let l: List<Ref<Lot>> = List::copy_all(&self.lots);
        l.shuffle(&q);
        for pass in 0..2 {
            for o in l.look() {
                if homes >= most { return; }
                let j: Job = o.p.peek().job.get();
                if o.scaly.get() > 0 || o.p.peek().beds.is_empty() || j == Job::RULER { continue; }
                let k: i32 = match j {
                    Job::MASON => { 0 }
                    Job::HERBALIST => { 1 }
                    Job::FISHER => { 2 }
                    Job::POTTER => { 3 }
                    Job::STARGAZER => { 4 }
                    Job::VILLAGER => { q.next_int_below(5) }
                    _ => { -1 }
                };
                if k < 0 || pass == 0 && j == Job::VILLAGER { continue; }
                o.scaly.set(k + 1);
                homes += 1;
                for c in List::copy_all(&o.p.peek().b.peek().cells).iter() {
                    if c[3] & 255 == Blocks::DOOR && c[1] == 1 {
                        let v: i32 = o.p.peek().b.peek().get(c[0], 2, c[2]);
                        if Blocks::st().KIND[v & 255] as i32 == Blocks::K_CUBE as i32 { o.p.peek().b.peek().set(c[0], 2, c[2], Blocks::AIR); }
                    }
                }
            }
        }
    }
    pub fn turn(&self, p: &Ref<houses::Plan>, t: i32) -> Ref<houses::Plan> {
        if self.turning.get() != *p {
            self.turning.set(p.clone());
            self.turns.set(Arr::<Ref<houses::Plan>>::new(4));
        }
        if !self.turns.peek()[t].is_null() { self.turns.peek()[t].clone() } else { self.turns.get().put(t, p.turned(t)) }
    }
    pub fn beside(&self, p: &Ref<houses::Plan>, s: &Arr<f64>, e: i32, relief: f64) -> Ref<Lot> {
        let nx: f64 = -s[3] * e as f64;
        let nz: f64 = s[2] * e as f64;
        let ax: bool = nx.abs() > nz.abs();
        let t: i32 = if ax { if nx > 0. { 1 } else { 3 } } else if nz > 0. { 2 } else { 0 };
        let q: f64 = 3.6 / max(0.72, (if ax { nx } else { nz }).abs());
        let x: i32 = (s[0] + (if ax { signum(nx) * q } else { 0. })).floor() as i32;
        let z: i32 = (s[1] + (if ax { 0. } else { signum(nz) * q })).floor() as i32;
        let turned: Ref<houses::Plan> = self.turn(p, t);
        let mut l: Ref<Lot> = self.fit(&turned, x, z, relief, 1.9);
        // where a road runs askew the corners of a house would stand on it: further back there is room
        if l.is_null() && self.g.S.wilds.get() {
            {
                let mut back: i32 = 2;
                while back <= 7 && l.is_null() {
                    l = self.fit(&turned, x + (if ax { signum(nx) as i32 * back } else { 0 }), z + (if ax { 0 } else { signum(nz) as i32 * back }), relief,
                        1.9);
                    back += 2;
                }
            }
        }
        l
    }
    pub fn stalls(&self) {
        let n: i32 = 1 + self.site.size.get() + self.r.next_int_below(2);
        let a0: f64 = self.r.next_double() * 6.28;
        {
            let mut i: i32 = 0;
            let mut made: i32 = 0;
            while i < 72 && made < n {
                let a: f64 = a0 + i as f64 * 2.4;
                let d: f64 = (self.plaza.get() - 2) as f64 + (i / 14) as f64 * 1.5;
                let x: i32 = (self.site.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * d).floor() as i32;
                let z: i32 = (self.site.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * d).floor() as i32;
                let ax: bool = hpcore::exact::cos(a).abs() > hpcore::exact::sin(a).abs();
                let t: i32 = if ax { if hpcore::exact::cos(a) > 0. { 1 } else { 3 } } else if hpcore::exact::sin(a) > 0. { 2 } else { 0 };
                let j: Job = if made == 0 { Job::MERCHANT } else { Job::of_2(if self.r.next_boolean() { 2 } else { 1 }, &self.r).get(0) };
                let l: Ref<Lot> = self.fit(&self.draw.stall(j, made == 0).turned(t), x, z, 3., 1.7);
                if !l.is_null() {
                    self.lots.add(l.clone());
                    made += 1;
                }
                i += 1;
            }
        }
    }
    /// A trade that has both a workshop and a stall would stand twice in the village: such a stall sells what the fields give.
    pub fn staff(&self) {
        for l in self.lots.look() {
            if l.p.peek().beds.is_empty() && !l.p.peek().work.peek().is_null() {
                for o in self.lots.look() {
                    if *o != *l && o.p.peek().job.get() == l.p.peek().job.get() {
                        l.p.peek().job.set(Job::FARMER);
                        break;
                    }
                }
            }
        }
    }
    pub fn farm(&self, l: &Ref<Lot>, n: i32) {
        {
            let mut k: i32 = 0;
            let mut made: i32 = 0;
            while k < 120 && made < n {
                'c4: {
                    let w: i32 = 9 + 2 * self.r.next_int_below(3);
                    let d: i32 = 9 + 2 * self.r.next_int_below(4);
                    let a: f64 = self.r.next_double() * 6.2832;
                    let q: f64 = 9. + self.r.next_double() * (14. + k as f64 * 0.15);
                    let cx: i32 = ((l.x0.get() + l.x1.get()) as f64 / 2. + hpcore::exact::cos(a) * q) as i32;
                    let cz: i32 = ((l.z0.get() + l.z1.get()) as f64 / 2. + hpcore::exact::sin(a) * q) as i32;
                    let x0: i32 = cx - w / 2;
                    let z0: i32 = cz - d / 2;
                    let x1: i32 = x0 + w - 1;
                    let z1: i32 = z0 + d - 1;
                    if hypot((cx - self.site.x.get()) as f64, (cz - self.site.z.get()) as f64) < (self.plaza.get() + 9) as f64 || self.overlaps(x0 - 1, z0 - 1,
                        x1 + 1, z1 + 1, 2.6) { break 'c4; }
                    if self.g.S.wilds.get() {
                        let mut crossed: bool = false;
                        for p in self.paths.look() {
                            crossed |= p[0] > (x0 - 2) as f64 && p[0] < (x1 + 3) as f64 && p[1] > (z0 - 2) as f64 && p[1] < (z1 + 3) as f64;
                        }
                        if crossed { break 'c4; }
                    }
                    // nobody's way home leads through a fence
                    let mut lo: f64 = 1e9;
                    let mut hi: f64 = -1e9;
                    let mut wet: bool = false;
                    for i in 0..=3 {
                        for j in 0..=3 {
                            let v: Arr<f64> = self.at(x0 + (x1 - x0) * i / 3, z0 + (z1 - z0) * j / 3);
                            lo = min(lo, v[0]);
                            hi = max(hi, v[0]);
                            wet |= v[0] < Blocks::SEA as f64 + 1.2 || v[1] < 3.;
                        }
                    }
                    if wet || hi - lo > 4.5 { break 'c4; }
                    self.fields.add(arr![x0, z0, x1, z1]);
                    made += 1;
                    let crop: i32 = Town::st().CROP[self.r.next_int_below(if self.site.style.get() == Houses::st().PINE
                        || self.site.style.get() == Houses::st().HILL { 5 } else { 6 })];
                    let other: i32 = Town::st().CROP[self.r.next_int_below(5)];
                    let ax: bool = w > d;
                    let gate: i32 = (if ax { cx } else { cz }) + self.r.next_int_below(3) - 1;
                    for z in z0..=z1 {
                        for x in x0..=x1 {
                            let ex: bool = x == x0 || x == x1;
                            let ez: bool = z == z0 || z == z1;
                            if ex || ez {
                                let open: bool = if ax { z == z1 && (x - gate).abs() < 2 } else { x == x1 && (z - gate).abs() < 2 };
                                if !open {
                                    self.f.paint(x, self.floor(x as f64, z as f64), z, 0, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE), 0);
                                } else { self.f.paint(x, self.floor(x as f64, z as f64), z, Blocks::PATH, 0, 0); }
                                continue;
                            }
                            let row: i32 = if ax { z - z0 } else { x - x0 };
                            let half: i32 = (if ax { z1 - z0 } else { x1 - x0 }) / 2;
                            let furrow: bool = row % 3 == 0;
                            self.f.paint(x, self.floor(x as f64, z as f64), z, Blocks::TILTH, if furrow { 0 } else if x == cx
                                && z == cz { Props::at_3(Props::SCARECROW, self.r.next_int_below(4),
                                self.r.next_int_below(8)) } else if row < half { crop } else { other }, 0);
                        }
                    }
                    self.field_work.add(arr![if ax { cx } else { x0 + 3 }, self.floor((if ax { cx } else { x0 + 3 }) as f64, (if ax { z0
                        + 3 } else { cz }) as f64), if ax { z0 + 3 } else { cz }, if ax { 3 } else { 1 }]);
                }
                k += 1;
            }
        }
    }
    pub fn lamps(&self) {
        let fine: bool = self.site.style.get() != Houses::st().PINE && self.site.style.get() != Houses::st().STEPPE
            && self.site.style.get() != Houses::st().FEN && self.site.size.get() > 0;
        for s in self.streets.look() {
            {
                let mut i: i32 = 3;
                while i < s.size() {
                    'c5: {
                        let p: Arr<f64> = s.get(i);
                        let e: i32 = if i / 7 % 2 == 0 { 1 } else { -1 };
                        let x: i32 = (p[0] - p[3] * e as f64 * 2.3).floor() as i32;
                        let z: i32 = (p[1] + p[2] * e as f64 * 2.3).floor() as i32;
                        if self.overlaps(x, z, x, z, 0.) || !self.ward.peek().is_null() && self.ward.peek().on(x, z) { break 'c5; }
                        let ax: bool = p[3].abs() > p[2].abs();
                        let side: i32 = if ax { if -p[3] * e as f64 > 0. { 0 } else { 1 } } else if p[2] * e as f64 > 0. { 2 } else { 3 };
                        if fine { self.f.paint(x, self.floor(x as f64, z as f64), z, 0, Props::at(Props::LAMPPOST, side), 0); } else {
                            self.f.paint(x, self.floor(x as f64, z as f64), z, 0, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE), Blocks::LANTERN);
                        }
                    }
                    i += 7;
                }
            }
        }
        {
            let mut i: i32 = 0;
            while i < 10 + self.site.size.get() * 8 {
                'c6: {
                    let a: f64 = self.r.next_double() * 6.2832;
                    let d: f64 = self.plaza.get() as f64 + self.r.next_double() * (self.site.radius.get() - self.plaza.get() as f64 - 14.);
                    let x: i32 = (self.site.x.get() as f64 + hpcore::exact::cos(a) * d) as i32;
                    let z: i32 = (self.site.z.get() as f64 + hpcore::exact::sin(a) * d) as i32;
                    if self.overlaps(x - 1, z - 1, x + 1, z + 1, 1.9) || !self.ward.peek().is_null() && (self.ward.peek().on(x, z) || self.ward.peek().on(x
                        + 2, z) || self.ward.peek().on(x - 2, z) || self.ward.peek().on(x, z + 2) || self.ward.peek().on(x, z - 2)) { break 'c6; }
                    let k: Arr<i32> = arr![Props::BARREL, Props::SHRUB, Props::HAY, Props::LOGPILE, Props::CRATE, Props::SHRUB, Props::SACKS, Props::TROUGH];
                    self.f.paint(x, self.floor(x as f64, z as f64), z, 0, Props::at_3(k[self.r.next_int_below(k.len())], self.r.next_int_below(4), arr![1, 3,
                        8, 10, 2][self.r.next_int_below(5)]), 0);
                }
                i += 1;
            }
        }
    }
    pub fn paint(&self) {
        for z in -self.plaza.get() - 2..=self.plaza.get() + 2 {
            for x in -self.plaza.get() - 2..=self.plaza.get() + 2 {
                if hypot(x as f64, z as f64) < self.plaza.get() as f64 + 1.4 * self.g.N.n2((self.site.x.get() + x) as f64 * 0.23, (self.site.z.get()
                    + z) as f64 * 0.23) { self.way(self.site.x.get() + x, self.site.z.get() + z); }
            }
        }
        for p in self.road.iter() { self.around(&p, 1.75); }
        for p in self.gateways.iter() { self.around(&p, 1.9); }
        for p in self.paths.iter() { self.around(&p, 1.05); }
    }
    pub fn around(&self, p: &Arr<f64>, q: f64) {
        let n: i32 = 3;
        for dz in -n..=n {
            for dx in -n..=n {
                let x: i32 = p[0].floor() as i32 + dx;
                let z: i32 = p[1].floor() as i32 + dz;
                if hypot(x as f64 + 0.5 - p[0], z as f64 + 0.5 - p[1]) < q + 0.45 * self.g.N.n2(x as f64 * 0.31, z as f64 * 0.31) { self.way(x, z); }
            }
        }
    }
    pub fn way(&self, x: i32, z: i32) {
        for q in self.fields.look() {
            if x >= q[0] && x <= q[2] && z >= q[1] && z <= q[3] { return; }
        }
        self.f.paint(x, self.floor(x as f64, z as f64), z, Blocks::PATH, 0, 0);
    }
    // ------------------------------------------------------------ people
    /// Everyone gets a bed, a place of work and a face of their own.
    pub fn residents(&self) {
        let free: List<Ref<Lot>> = List::new();
        for l in self.lots.iter() {
            if l.p.peek().beds.is_empty() && !l.p.peek().work.peek().is_null() { free.add(l.clone()); }
        }
        let mut fw: i32 = 0;
        let mut gp: i32 = 0;
        for l in self.lots.iter() {
            {
                let mut i: i32 = 0;
                while i < l.p.peek().beds.size() {
                    let b: Arr<i32> = l.p.peek().beds.get(i);
                    let mut j: Job = l.p.peek().folk.get(i);
                    let mut w: Arr<i32> = if i == 0 { l.p.peek().work.get() } else { Arr::NULL };
                    let mut at: Ref<Lot> = l.clone();
                    if j == Job::VILLAGER && !free.is_empty() {
                        at = free.remove_at(0);
                        j = at.p.peek().job.get();
                        w = at.p.peek().work.get();
                    }
                    let mut wx: i32 = Default::default();
                    let mut wy: i32 = Default::default();
                    let mut wz: i32 = Default::default();
                    let mut ws: i32 = Default::default();
                    if j == Job::GUARD && l.p.peek().job.get() == Job::RULER {
                        let q: Arr<i32> = l.p.peek().posts.get(i & 1);
                        wx = l.x.get() + q[0];
                        wy = l.y.get() + q[1];
                        wz = l.z.get() + q[2];
                        ws = q[3];
                    } else if j == Job::FARMER && fw < self.field_work.size() {
                        let q: Arr<i32> = self.field_work.get(rt::num::inc(&mut fw));
                        wx = q[0];
                        wy = q[1];
                        wz = q[2];
                        ws = q[3];
                    } else if j == Job::GUARD && !self.ward.peek().is_null() && gp < self.ward.peek().posts.size() {
                        let q: Arr<i32> = self.ward.peek().posts.get(gp);
                        gp += 1;
                        wx = q[0];
                        wy = q[1];
                        wz = q[2];
                        ws = q[3];
                    } else if !w.is_null() && !(j == Job::SCRIBE || j == Job::GUARD && l.p.peek().job.get() == Job::ELDER) {
                        wx = at.x.get() + w[0];
                        wy = at.y.get() + w[1];
                        wz = at.z.get() + w[2];
                        ws = w[3];
                    } else if j == Job::GUARD && !self.ward.peek().is_null() {
                        wx = self.site.x.get();
                        wy = -1;
                        wz = self.site.z.get();
                        ws = 0;
                        // the others walk along the wall
                    } else if j == Job::GUARD && !self.streets.is_empty() {
                        let q: Arr<f64> = self.streets.get((i + l.x.get() & 0xff) % self.streets.size()).get(0);
                        wx = q[0] as i32;
                        wz = q[1] as i32;
                        wy = self.floor(wx as f64, wz as f64);
                        ws = if q[2].abs() > q[3].abs() { if q[2] > 0. { 1 } else { 0 } } else if q[3] > 0. { 3 } else { 2 };
                    } else {
                        wx = self.site.x.get();
                        wy = -1;
                        wz = self.site.z.get();
                        ws = 0;
                    }
                    self.f.npcs.add(arr![l.x.get() + b[0], l.y.get() + b[1], l.z.get() + b[2], wx, wy, wz, ws, j.ordinal(),
                        self.r.next_int_below(1_i32 << 20) | (if i == 0 && j != Job::CHILD && j != Job::GUARD { l.scaly.get() << 20 } else { 0 })]);
                    i += 1;
                }
            }
        }
        {
            let mut i: i32 = 0;
            while i < 40 && self.spots.size() < 14 {
                let a: f64 = i as f64 * 2.4;
                let d: f64 = 6.5 + self.r.next_double() * (self.plaza.get() - 7) as f64;
                let x: f64 = self.site.x.get() as f64 + 0.5 + hpcore::exact::cos(a) * d;
                let z: f64 = self.site.z.get() as f64 + 0.5 + hpcore::exact::sin(a) * d;
                if !self.overlaps(x.floor() as i32, z.floor() as i32, x.floor() as i32, z.floor() as i32, 0.) { self.spots.add(arr![x, self.h(x, z), z]); }
                i += 1;
            }
        }
        for l in self.lots.look() {
            if l.p.peek().beds.size() > 0 { self.spots.add(arr![l.x.get() as f64 + 0.5, l.y.get() as f64, l.z.get() as f64 + 0.5]); }
        }
    }
    /// Trees and boulders stay away from everything built.
    pub fn clear(&self) {
        for l in self.lots.look() { self.f.busy(l.x0.get() - 4, l.z0.get() - 4, l.x1.get() + 4, l.z1.get() + 4); }
        for q in self.fields.look() { self.f.busy(q[0] - 3, q[1] - 3, q[2] + 3, q[3] + 3); }
        for p in self.road.look() { self.f.busy(p[0] as i32 - 3, p[1] as i32 - 3, p[0] as i32 + 3, p[1] as i32 + 3); }
        for p in self.paths.look() { self.f.busy(p[0] as i32 - 2, p[1] as i32 - 2, p[0] as i32 + 2, p[1] as i32 + 2); }
        self.f.busy(self.site.x.get() - self.plaza.get() - 3, self.site.z.get() - self.plaza.get() - 3, self.site.x.get() + self.plaza.get() + 3,
            self.site.z.get() + self.plaza.get() + 3);
    }
    /// Everything to sit on, outside and where guests are welcome: x, y, z, side. Looked up again now and then, since people build.
    pub fn seats(&self, w: &Ref<World>, now: f64) -> List<Arr<i32>> {
        if !self.chairs.peek().is_null() && now - self.chair_t.get() < 40. { return self.chairs.get(); }
        self.chair_t.set(now);
        let l: List<Arr<i32>> = List::new();
        Town::scan(w, &l, self.site.x.get() - self.plaza.get() - 6, self.h(self.site.x.get() as f64, self.site.z.get() as f64) as i32,
            self.site.z.get() - self.plaza.get() - 6, self.site.x.get() + self.plaza.get() + 6, self.site.z.get() + self.plaza.get() + 6);
        for q in self.lots.look() {
            if q.p.peek().job.get() == Job::INNKEEPER || q.p.peek().job.get() == Job::ELDER { Town::scan(w, &l, q.x0.get(), q.y.get() + 2, q.z0.get(),
                q.x1.get(), q.z1.get()); }
        }
        self.chairs.put(l.clone())
    }
    pub fn scan(w: &Ref<World>, l: &List<Arr<i32>>, x0: i32, y: i32, z0: i32, x1: i32, z1: i32) {
        for x in x0..=x1 {
            for z in z0..=z1 {
                if w.ready(x as f64, z as f64) {
                    for k in y - 4..=y + 4 {
                        let v: i32 = w.get(x, k, z);
                        if Props::seat(v & 255) > 0. {
                            let q: Arr<i32> = arr![x, k, z, v >> 8 & 3];
                            let mut had: bool = false;
                            for o in l.look() {
                                if o[0] == x && o[1] == k && o[2] == z {
                                    had = true;
                                    break;
                                }
                            }
                            if !had { l.add(q.clone()); }
                        }
                    }
                }
            }
        }
    }
    /// Is this place inside one of the houses or right next to it?
    pub fn indoors(&self, x: f64, z: f64) -> bool {
        for l in self.lots.look() {
            if x >= l.x0.get() as f64 && x <= l.x1.get() as f64 && z >= l.z0.get() as f64 && z <= l.z1.get() as f64 { return true; }
        }
        false
    }
}

/// Where a village lies and what it is called. Cheap to work out, so the map and the start search can ask for many.
#[derive(Default)]
#[repr(C)]
pub struct Site {
    /// Who built it, by Town.FOLK; -1 in worlds of older versions.
    pub folk: Var<i32>,
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub size: Var<i32>,
    pub bio: Var<i32>,
    pub radius: Var<f64>,
    pub name: Var<Str>,
    pub state: Var<Ref<planet::State>>,
    pub style: Var<Ref<houses::Style>>,
    pub seed: Var<i32>,
    /// Who troubles the town, and the way to where they live, as an angle from east over south.
    pub foe: Var<actor::Kind>,
    pub lair: Var<f64>,
}
impl rt::Obj for Site {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 408, name: "hp.Town$Site", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.state, to);
        rt::cycles::see(&self.style, to);
        rt::cycles::see(&self.foe, to);
    }
}
#[allow(dead_code)]
impl Site {
    pub fn new() -> Ref<Site> {
        let it = Ref::<Site>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.folk.set(-1); }
    /// For example "Market town of the Duchy of Hallmere".
    pub fn about(&self) -> Str {
        let s: Str = if self.size.get() == 0 { cat!("small ", self.style.get().town) } else if self.size.get() == Town::LARGE { cat!("great ",
            self.style.get().town) } else { self.style.get().town.clone() };
        cat!(upper(s.char_at(0)), s.substring(1), " of the ", self.state.peek().full())
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Lot {
    pub p: Var<Ref<houses::Plan>>,
    /// 1 to 5 when lizard folk live here, see Lizard.
    pub scaly: Var<i32>,
    pub x: Var<i32>,
    pub y: Var<i32>,
    pub z: Var<i32>,
    pub x0: Var<i32>,
    pub x1: Var<i32>,
    pub z0: Var<i32>,
    pub z1: Var<i32>,
}
impl rt::Obj for Lot {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 409, name: "hp.Town$Lot", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.p, to); }
}
#[allow(dead_code)]
impl Lot {
    pub fn new() -> Ref<Lot> {
        let it = Ref::<Lot>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

/// What only the settlements of realms have (core/src/realm/town.rs): finished buildings and their rooms, quarters (name, x, z) and sights (kind, x, y, z).
#[derive(Default)]
#[repr(C)]
pub struct Realm {
    pub buildings: i32,
    pub rooms: i32,
    pub quarters: List<Arr<i32>>,
    pub sights: List<Arr<i32>>,
}
impl rt::Obj for Realm {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 410, name: "hp.Town$Realm", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.quarters, to);
        rt::cycles::see(&self.sights, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.buildings, &o.buildings) && rt::Key::same(&self.rooms, &o.rooms) && rt::Key::same(&self.quarters, &o.quarters)
            && rt::Key::same(&self.sights, &o.sights))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.buildings)), rt::Key::hash(&self.rooms)),
            rt::Key::hash(&self.quarters)), rt::Key::hash(&self.sights)))
    }
}
#[allow(dead_code)]
impl Realm {
    pub fn new(buildings: i32, rooms: i32, quarters: &List<Arr<i32>>, sights: &List<Arr<i32>>) -> Ref<Realm> { Ref::new(Realm { buildings, rooms,
        quarters: quarters.clone(), sights: sights.clone() }) }
}

