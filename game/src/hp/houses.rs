#[allow(unused_imports)]
use crate::prelude::*;

/// Draws furnished buildings: homes, workshops for every trade and four kinds of main halls, in the building style of a
/// region. The origin is the ground cell in front of the door; a building extends towards -z. Two buildings are never
/// quite the same: size, storeys, roof, windows, porch and furniture vary.
#[derive(Default)]
#[repr(C)]
pub struct Houses {
    pub s: Fin<Ref<Style>>,
    pub r: Fin<Random>,
    pub dye_a: Fin<i32>,
    pub dye_b: Fin<i32>,
    pub wool: Fin<i32>,
    pub b: Var<Ref<Blueprint>>,
    pub p: Var<Ref<Plan>>,
    pub post: Var<i32>,
    pub wall: Var<i32>,
    pub base: Var<i32>,
    pub floor: Var<i32>,
    pub roof: Var<i32>,
    pub trim: Var<i32>,
    /// Does the roof come down over the door?
    pub eave: Var<bool>,
    /// Chooses between plain and pretty furniture without touching the plan of the house.
    pub own: Var<Random>,
    pub plans: Var<i32>,
}
impl rt::Obj for Houses {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 264, name: "hp.Houses", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.p, to);
        rt::cycles::see(&self.own, to);
    }
}
/// What all of `Houses` share.
#[derive(Default)]
pub struct HousesStatics {
    pub CAMP: Fin<Ref<Style>>,
    pub COURT: Fin<Ref<Style>>,
    pub VALE: Fin<Ref<Style>>,
    pub HILL: Fin<Ref<Style>>,
    pub PINE: Fin<Ref<Style>>,
    pub DESERT: Fin<Ref<Style>>,
    pub BLOSSOM: Fin<Ref<Style>>,
    pub FEN: Fin<Ref<Style>>,
    pub STEPPE: Fin<Ref<Style>>,
    pub GROVE: Fin<Ref<Style>>,
    /// In the order of STYLES in build/houses.rs.
    pub ALL: Fin<Arr<Ref<Style>>>,
    pub SIDE: Fin<Arr<i32>>,
}
static HOUSES_STATICS: rt::shared::Statics<HousesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Houses {
    #[inline]
    pub fn st() -> &'static HousesStatics { HOUSES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HousesStatics) {
        Fin::init(&st.CAMP, Style::new(&s!("stone camp"), &arr![Blocks::LOG_OAK, Blocks::COBBLE], &arr![Blocks::DIRT, Blocks::COBBLE, Blocks::LOG_OAK],
            &arr![Blocks::STONE], &arr![Blocks::PATH], &arr![Blocks::THATCH], &arr![Roof::GABLE], Roof::GABLE, 0.));
        Fin::init(&st.COURT, Style::new(&s!("high court"), &arr![Blocks::MARBLE], &arr![Blocks::PLASTER, Blocks::BR_STONE], &arr![Blocks::BR_SLATE],
            &arr![Blocks::P_BIRCH], &arr![Blocks::ROOF_BLUE, Blocks::ROOF_TEAL], &arr![Roof::HIP, Roof::DOME], Roof::DOME, 0.2));
        Fin::init(&st.VALE, Style::new(&s!("market town"), &arr![Blocks::LOG_OAK, Blocks::LOG_OAK, Blocks::LOG_BIRCH], &arr![Blocks::PLASTER, Blocks::TIMBER,
            Blocks::PLASTER], &arr![Blocks::COBBLE, Blocks::BR_STONE], &arr![Blocks::P_OAK, Blocks::P_BIRCH], &arr![Blocks::ROOF_RED, Blocks::ROOF_BLUE,
            Blocks::THATCH, Blocks::ROOF_TEAL], &arr![Roof::GABLE, Roof::GABLE, Roof::HIP], Roof::GABLE, 0.08));
        Fin::init(&st.HILL, Style::new(&s!("stone town"), &arr![Blocks::BR_SLATE, Blocks::BR_STONE], &arr![Blocks::BR_STONE, Blocks::COBBLE, Blocks::BR_STONE,
            Blocks::BR_MOSSY], &arr![Blocks::BR_SLATE, Blocks::COBBLE], &arr![Blocks::P_OAK, Blocks::P_PINE], &arr![Blocks::ROOF_BLUE, Blocks::ROOF_BLUE,
            Blocks::THATCH], &arr![Roof::GABLE, Roof::HIP, Roof::GABLE], Roof::HIP, 0.18));
        Fin::init(&st.PINE, Style::new(&s!("timber hold"), &arr![Blocks::LOG_PINE], &arr![Blocks::P_PINE, Blocks::LOG_PINE, Blocks::TIMBER],
            &arr![Blocks::COBBLE, Blocks::BR_SLATE], &arr![Blocks::P_PINE], &arr![Blocks::THATCH, Blocks::ROOF_BLUE, Blocks::THATCH], &arr![Roof::GABLE],
            Roof::GABLE, 0.));
        Fin::init(&st.DESERT, Style::new(&s!("oasis town"), &arr![Blocks::BR_SAND, Blocks::BR_CLAY], &arr![Blocks::BR_SAND, Blocks::PLASTER, Blocks::BR_SAND],
            &arr![Blocks::BR_CLAY, Blocks::BR_SAND], &arr![Blocks::BR_CLAY, Blocks::P_PALM], &arr![Blocks::BR_SAND, Blocks::ROOF_TEAL], &arr![Roof::FLAT,
            Roof::FLAT, Roof::DOME], Roof::DOME, 0.12));
        Fin::init(&st.BLOSSOM, Style::new(&s!("garden town"), &arr![Blocks::LOG_CHERRY], &arr![Blocks::PLASTER, Blocks::P_CHERRY, Blocks::PLASTER],
            &arr![Blocks::MARBLE, Blocks::BR_STONE], &arr![Blocks::P_CHERRY, Blocks::P_BIRCH], &arr![Blocks::ROOF_TEAL, Blocks::ROOF_RED, Blocks::ROOF_BLUE],
            &arr![Roof::PAGODA, Roof::PAGODA, Roof::HIP], Roof::PAGODA, 0.05));
        Fin::init(&st.FEN, Style::new(&s!("reed village"), &arr![Blocks::LOG_PALM, Blocks::LOG_BIRCH], &arr![Blocks::P_PALM, Blocks::TIMBER, Blocks::P_BIRCH],
            &arr![Blocks::COBBLE, Blocks::BR_MOSSY], &arr![Blocks::P_PALM, Blocks::P_BIRCH], &arr![Blocks::THATCH], &arr![Roof::HIP, Roof::GABLE], Roof::GABLE,
            0.40));
        Fin::init(&st.STEPPE, Style::new(&s!("camp"), &arr![Blocks::LOG_OAK, Blocks::LOG_PALM], &arr![Blocks::WOOL, Blocks::PLASTER, Blocks::TIMBER],
            &arr![Blocks::BR_CLAY, Blocks::COBBLE], &arr![Blocks::P_OAK], &arr![Blocks::THATCH, Blocks::WOOL_RED, Blocks::WOOL_GOLD], &arr![Roof::GABLE,
            Roof::HIP], Roof::GABLE, 0.65));
        Fin::init(&st.GROVE, Style::new(&s!("elder grove"), &arr![Blocks::ANCIENTWOOD | Blocks::PLACED, Blocks::LOG_BIRCH], &arr![Blocks::P_BIRCH,
            Blocks::BR_MOSSY, Blocks::PLASTER], &arr![Blocks::BR_MOSSY, Blocks::COBBLE], &arr![Blocks::P_BIRCH], &arr![Blocks::ROOF_TEAL, Blocks::THATCH],
            &arr![Roof::HIP, Roof::PAGODA], Roof::PAGODA, 0.55));
        Fin::init(&st.ALL, arr![Houses::st().CAMP.clone(), Houses::st().COURT.clone(), Houses::st().VALE.clone(), Houses::st().HILL.clone(),
            Houses::st().PINE.clone(), Houses::st().DESERT.clone(), Houses::st().BLOSSOM.clone(), Houses::st().FEN.clone(), Houses::st().STEPPE.clone(),
            Houses::st().GROVE.clone()]);
        Fin::init(&st.SIDE, arr![2, 3, 1, 0]);
    }
    /// a and b are the colours of the state.
    pub fn new(s: &Ref<Style>, r: &Random, a: i32, b: i32) -> Ref<Houses> {
        let it = Ref::<Houses>::alloc(); it.construct(s, r, a, b); it
    }
    pub fn construct(&self, s: &Ref<Style>, r: &Random, a: i32, b: i32) {
        self.own.set(Random::new(1));
        Fin::init(&self.s, s.clone());
        Fin::init(&self.r, r.clone());
        Fin::init(&self.dye_a, Props::dye(a));
        Fin::init(&self.dye_b, Props::dye(b));
        Fin::init(&self.wool, if self.dye_a.get() == 1 || self.dye_a.get() == 13 || self.dye_a.get() == 7 { Blocks::WOOL_RED } else if self.dye_a.get() == 3
            || self.dye_a.get() == 0 { Blocks::WOOL_GOLD } else { Blocks::WOOL_BLUE });
    }
    pub fn style(bio: i32, high: bool) -> Ref<Style> {
        match bio {
            3 | Gen::GLADE => { Houses::st().BLOSSOM.clone() }
            4 | Gen::BADLANDS => { Houses::st().DESERT.clone() }
            5 => { Houses::st().STEPPE.clone() }
            6 | 10 | Gen::MARSH => { Houses::st().FEN.clone() }
            7 | 8 => { Houses::st().PINE.clone() }
            Gen::MOOR | 9 => { Houses::st().HILL.clone() }
            Gen::ELDER | 1 => { Houses::st().GROVE.clone() }
            _ => { if high { Houses::st().HILL.clone() } else { Houses::st().VALE.clone() } }
        }
    }
    // ------------------------------------------------------------ roofs for others who draw
    pub fn cone_8(b: &Ref<Blueprint>, cx: i32, cz: i32, q: f64, y: i32, step: f64, id: i32, tip: i32) {
        let h: Ref<Houses> = Houses::new(&Houses::st().VALE, &Random::new(1), 0, 0);
        h.b.set(b.clone());
        h.cone(cx, cz, q, y, step, id, tip);
    }
    pub fn cover_10(b: &Ref<Blueprint>, f: Roof, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, roof: i32, trim: i32, wall: i32) {
        let h: Ref<Houses> = Houses::new(&Houses::st().VALE, &Random::new(x0 as i64 * 31 + z0 as i64), 0, 0);
        h.b.set(b.clone());
        h.roof.set(roof);
        h.trim.set(h.post.put(trim));
        h.wall.set(wall);
        h.floor.set(Blocks::P_OAK);
        h.cover(x0, x1, z0, z1, y, f, wall);
    }
    pub fn any(&self, a: &Arr<i32>) -> i32 { a[self.r.next_int_below(a.len())] }
    pub fn one(&self, l: &Arr<Str>) -> i32 { Home::id(&l[self.own.peek().next_int_below(l.len())].clone()) }
    /// Every home is furnished a little differently: some have what the workshops of Hearthvale make.
    pub fn alt(&self, id: i32) -> i32 {
        if self.own.peek().next_int_below(10) < 3 { return id; }
        match id {
            Blocks::CHEST => {
                self.one(&arr![s!("Honeycomb Hutch"), s!("Pantry Cupboard"), s!("Orchard Sideboard"), s!("Lavender Press")])
            }
            Blocks::FURNACE => { self.one(&arr![s!("Rosehip Range"), s!("Rosehip Range"), s!("Inglenook Hearth")]) }
            Blocks::SHELF => {
                if self.own.peek().next_int_below(3) > 0 { id } else { self.one(&arr![s!("Book Nook"), s!("Clover Desk")]) }
            }
            Props::CHAIR => { self.one(&arr![s!("Quilted Rocker"), s!("Pumpkin Chair"), s!("Braided Footstool")]) }
            Props::BARREL => { self.one(&arr![s!("Butter Churn"), s!("Mouse Pantry"), s!("Slipper Bench")]) }
            Props::VASES => { self.one(&arr![s!("Rosewood Vanity"), s!("Cottage Clock"), s!("Mossy Washstand")]) }
            Props::TABLE => { self.one(&arr![s!("Round Tea Table"), s!("Bakers Island")]) }
            Props::CRATE => {
                if self.own.peek().next_boolean() { id } else { self.one(&arr![s!("Mouse Pantry"), s!("Cat Hearth Basket")]) }
            }
            _ => { id }
        }
    }
    pub fn wide(id: i32) -> bool {
        if !Home::is(id) { return false; }
        let q: Arr<f64> = Home::box_(&Home::st().OF[id]);
        q[3] - q[0] > 1.12
    }
    pub fn begin(&self, job: Job, name: &Str) {
        self.own.set(Random::new(job.ordinal() as i64 * 7919 + self.dye_a.get() as i64 * 131 + self.dye_b.get() as i64 * 17
            + self.plans.inc() as i64 * 104729));
        self.b.set(Blueprint::new(name));
        self.p.set(Plan::new());
        self.p.peek().b.set(self.b.get());
        self.p.peek().job.set(job);
        self.post.set(self.any(&self.s.posts));
        self.wall.set(self.any(&self.s.walls));
        self.base.set(self.any(&self.s.bases));
        self.floor.set(self.any(&self.s.floors));
        self.roof.set(self.any(&self.s.roofs));
        if self.wall.get() == self.post.get() { self.post.set(Blocks::LOG_OAK); }
        self.trim.set(if self.s == Houses::st().HILL { Blocks::P_PINE } else if self.s == Houses::st().DESERT { Blocks::BR_CLAY } else if self.s == Houses::st().FEN { Blocks::LOG_PALM } else if self.s == Houses::st().GROVE { Blocks::LOG_BIRCH } else if self.s == Houses::st().BLOSSOM { Blocks::LOG_CHERRY } else if self.s == Houses::st().PINE { Blocks::LOG_PINE } else { Blocks::LOG_OAK });
    }
    /// Draws the building a trade needs.
    pub fn build(&self, job: Job) -> Ref<Plan> {
        match job {
            Job::ELDER => { self.hall() }
            Job::RULER => { self.manor() }
            Job::SMITH => { self.smithy() }
            Job::ENCHANTER => { self.spire() }
            Job::MILLER => { self.windmill() }
            Job::INNKEEPER => { self.inn() }
            Job::MERCHANT => { self.stall(Job::MERCHANT, true) }
            Job::STARGAZER => { self.observatory() }
            Job::GUARD => { self.watch() }
            Job::FARMER => { self.barn() }
            _ => { if self.r.next_double() < self.s.round { self.round(job, 4, Roof::CONE) } else { self.house(job) } }
        }
    }
    /// A weathercock on the ridge: always for those who live by the weather, now and then for others.
    pub fn vane(&self) {
        let must: bool = match self.p.peek().job.get() {
            Job::FARMER | Job::FISHER | Job::MILLER | Job::HUNTER | Job::BEEKEEPER | Job::ELDER => { true }
            _ => { false }
        };
        if !must && self.own.peek().next_int_below(6) > 0 { return; }
        let mut best: Arr<i32> = Arr::NULL;
        let mut least: f64 = 1e9;
        let mut top: i32 = -9;
        for c in self.b.peek().cells.look() {
            if Blocks::st().KIND[c[3] & 255] as i32 == Blocks::K_CUBE as i32 { top = max(top, c[1]); }
        }
        if top < 4 { return; }
        for c in self.b.peek().cells.look() {
            if c[1] != top || Blocks::st().KIND[c[3] & 255] as i32 != Blocks::K_CUBE as i32 || c[3] & 255 == Blocks::CRYSTAL_CYAN
                || Blocks::st().KIND[self.b.peek().get(c[0], top + 1, c[2]) & 255] as i32 != Blocks::K_AIR as i32 { continue; }
            let d: f64 = hypot(c[0] as f64 - (self.p.peek().x0.get() + self.p.peek().x1.get()) as f64 / 2., c[2] as f64 - (self.p.peek().z0.get()
                + self.p.peek().z1.get()) as f64 / 2.);
            if d < least {
                least = d;
                best = c.clone();
            }
        }
        if best.is_null() || self.b.peek().get(best[0], top, best[2]) >> 8 & 127 == Blocks::S_FENCE { return; }
        for c in self.b.peek().cells.look() {
            if c[1] >= top && c[3] & 255 >= Props::VANE && c[3] & 255 <= Props::PENNANT && (c[0] - best[0]).abs() + (c[2] - best[2]).abs() < 3 { return; }
        }
        self.b.peek().set(best[0], top + 1, best[2], Props::at(Props::VANE, self.own.peek().next_int_below(4)));
    }
    // ------------------------------------------------------------ homes and shops
    pub fn house(&self, job: Job) -> Ref<Plan> {
        self.begin(job, &job.title);
        let w: i32 = 7 + 2 * self.r.next_int_below(if job == Job::VILLAGER { 2 } else { 3 });
        let d: i32 = 7 + 2 * self.r.next_int_below(2);
        let floors: i32 = if self.r.next_int_below(5) < (if self.s == Houses::st().PINE || self.s == Houses::st().STEPPE
            || self.s == Houses::st().FEN { 1 } else { 3 }) { 2 } else { 1 };
        let f: Roof = self.s.shapes[self.r.next_int_below(self.s.shapes.len())];
        self.shell(w, d, floors, f);
        let x1: i32 = w / 2;
        if floors == 2 { self.stairs(x1 - 1, -d + 1); }
        self.room(-x1 + 1, x1 - 1, -d + 1, -2, 0, &self.trade(job), if floors == 2 { x1 - 1 } else { 99 });
        let porch: bool = floors == 1 && (f == Roof::GABLE || f == Roof::HIP) && self.r.next_int_below(5) < 3;
        self.front_3(job, x1, porch);
        if porch { self.porch(); }
        if floors == 2 && f == Roof::GABLE && self.r.next_int_below(5) < 3 { self.balcony(); }
        self.yard(job, x1, d);
        if f == Roof::GABLE || f == Roof::HIP { self.shed(x1, d); }
        self.beds(job, -x1 + 1, x1 - 1, -d + 1, if job.kind.get() == 3 { 2 } else { 1 });
        self.done(x1 + 1, d + 1)
    }
    pub fn done(&self, half: i32, deep: i32) -> Ref<Plan> {
        self.p.peek().x0.set(-half);
        self.p.peek().x1.set(half);
        self.p.peek().z0.set(-deep);
        self.p.peek().b.peek().set(0, -1, 0, self.base.get());
        self.dress();
        self.vane();
        self.p.get()
    }
    /// Walls with posts and windows, floors and a roof.
    pub fn shell(&self, w: i32, d: i32, floors: i32, f: Roof) {
        let x1: i32 = w / 2;
        let x0: i32 = -x1;
        let z0: i32 = -d;
        let z1: i32 = -1;
        self.b.peek().fill(x0, -1, z0, x1, -1, z1, self.base.get());
        self.b.peek().fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, self.floor.get());
        let up: i32 = self.any(&self.s.walls);
        for k in 0_i32..floors {
            let y: i32 = k * 4;
            let front: i32 = if k == 1 && f != Roof::FLAT && f != Roof::DOME { z1 + 1 } else { z1 };
            if k > 0 {
                self.b.peek().fill(x0, y - 1, z0, x1, y - 1, front, if self.base.get() == Blocks::MARBLE { Blocks::MARBLE } else { self.post.get() });
                self.b.peek().fill(x0 + 1, y - 1, z0 + 1, x1 - 1, y - 1, front - 1, self.floor.get());
                if front > z1 {
                    {
                        let mut x: i32 = x0;
                        while x <= x1 {
                            if x.abs() > 1 { self.b.peek().set(x, y - 2, front, Props::at(Props::CORBEL, 3)); }
                            x += max(2, x1);
                        }
                    }
                }
            }
            Blueprint::walls(self.b.peek(), x0, x1, z0, front, y, y + 2, self.post.get(), if k == 0 { self.base.get() } else { 0 },
                if k == 0 { self.wall.get() } else { up });
            for x in x0 + 1..x1 {
                if x.abs() % 2 != 0 || x.abs() < 2 && k == 0 { continue; }
                self.pane(x, y + 1, front, true);
                if self.r.next_int_below(4) > 0 { self.pane(x, y + 1, z0, true); }
            }
            for z in (z0 + 2..front).step_by(2) {
                self.pane(x0, y + 1, z, false);
                self.pane(x1, y + 1, z, false);
            }
            if k == 0 && w >= 9 {
                for x in arr![-1, 1].iter() {
                    self.b.peek().set(x, 0, z1, self.post.get()).set(x, 1, z1, self.post.get()).set(x, 2, z1, self.post.get());
                }
            }
        }
        self.b.peek().fill(-1, 0, 0, 1, 2, 1, Blocks::AIR);
        Blueprint::door(self.b.peek(), 0, 0, z1, 3);
        let y: i32 = floors * 4 - 1;
        let front: i32 = if floors == 2 && f != Roof::FLAT && f != Roof::DOME { 0 } else { z1 };
        self.cover(x0, x1, z0, front, y, f, up);
        // a chimney on the side of the hearth
        if f != Roof::FLAT && f != Roof::DOME {
            let top: i32 = y + (if f == Roof::GABLE { min(x1, d / 2) + 1 } else { 3 });
            let cz: i32 = z0 + 2 + self.r.next_int_below(2);
            let st: i32 = if self.base.get() == Blocks::MARBLE { Blocks::BR_STONE } else { self.base.get() };
            let wide: i32 = floors * 4 - 2;
            for q in 0..=top { self.b.peek().set(x0 - 1, q, cz, if q > wide + 1 && q < top { Blocks::BR_CLAY } else { st }); }
            // a broad hearth that narrows on the way up
            for q in 0..wide { self.b.peek().set(x0 - 1, q, cz + 1, st); }
            self.b.peek().set(x0 - 1, wide, cz + 1, Blueprint::sh(st, Blocks::S_SLOPE + 2));
            self.b.peek().set(x0 - 1, top + 1, cz, Props::at(Props::CHIMNEYPOT, 3));
            self.p.peek().smoke.add(arr![x0 - 1, top + 1, cz, 3]);
        }
    }
    pub fn pane(&self, x: i32, y: i32, z: i32, along_x: bool) {
        self.b.peek().set(x, y, z, Blueprint::sh(Blocks::GLASS, if along_x { Blocks::S_PANEL_X } else { Blocks::S_PANEL_Z }));
    }
    // ------------------------------------------------------------ roofs; y is the first layer above the walls
    pub fn cover(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, f: Roof, end: i32) {
        self.eave.set(true);
        match f {
            Roof::GABLE => {
                let mut along_x: bool = x1 - x0 > z1 - z0 || x1 - x0 == z1 - z0 && self.r.next_boolean();
                if (if along_x { z1 - z0 } else { x1 - x0 }) % 2 != 0 { along_x = !along_x; }
                if (if along_x { z1 - z0 } else { x1 - x0 }) % 2 != 0 { self.hip(x0, x1, z0, z1, y, 1, 99); } else {
                    self.eave.set(along_x);
                    self.gable(x0, x1, z0, z1, y, along_x, end);
                    self.dormers(x0, x1, z0, z1, y, along_x, end);
                }
            }
            Roof::HIP | Roof::CONE => { self.hip(x0, x1, z0, z1, y, 1, 99); }
            Roof::PAGODA => {
                self.eaves(x0, x1, z0, z1, y);
                self.hip(x0, x1, z0, z1, y, 1, 99);
            }
            Roof::FLAT => { self.flat(x0, x1, z0, z1, y); }
            Roof::DOME => {
                self.flat(x0, x1, z0, z1, y);
                let q: i32 = min(x1 - x0, z1 - z0) / 2 - 1;
                self.dome(0, (z0 + z1) / 2, q, y + 1, Blocks::ROOF_TEAL);
            }
            _ => {}
        }
    }
    pub fn gable(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, along_x: bool, end: i32) {
        let lo: i32 = if along_x { x0 } else { z0 };
        let hi: i32 = if along_x { x1 } else { z1 };
        let a: i32 = if along_x { z0 } else { x0 };
        let e: i32 = if along_x { z1 } else { x1 };
        let half: i32 = (e - a) / 2;
        let up: i32 = if along_x { 2 } else { 0 };
        for k in -1..=half {
            for u in lo - 1..=hi + 1 {
                // dark boards along the edge, crossed at the ridge
                let rim: bool = u < lo || u > hi;
                let t: i32 = if rim { self.trim.get() } else { self.roof.get() };
                if k == half {
                    self.put(along_x, u, y + k, a + half, if rim { Props::at(Props::FINIAL,
                        if along_x { 1 } else { 3 }) } else { Blueprint::sh(self.roof.get(), Blocks::S_SLAB) });
                } else {
                    self.put(along_x, u, y + k, a + k, Blueprint::sh(t, Blocks::S_SLOPE + up));
                    self.put(along_x, u, y + k, e - k, Blueprint::sh(t, Blocks::S_SLOPE + up + 1));
                }
                if k >= 0 && u >= lo && u <= hi {
                    for v in a + k + 1..e - k {
                        self.put(along_x, u, y + k, v, if u == lo || u == hi {
                            if v == a + half && k == 1 && half > 2 { Blueprint::sh(Blocks::GLASS,
                                if along_x { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else { end }
                        } else { Blocks::AIR });
                    }
                }
            }
        }
    }
    /// Small windows with roofs of their own, set into the slopes of a gable roof.
    pub fn dormers(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, along_x: bool, end: i32) {
        let lo: i32 = if along_x { x0 } else { z0 };
        let hi: i32 = if along_x { x1 } else { z1 };
        let a: i32 = if along_x { z0 } else { x0 };
        let e: i32 = if along_x { z1 } else { x1 };
        if (e - a) / 2 < 3 || hi - lo < 6 || self.r.next_int_below(4) == 0 { return; }
        let mid: i32 = (lo + hi) / 2;
        let at: Arr<i32> = if hi - lo >= 10 { arr![mid - 3, mid + 3] } else { arr![mid] };
        for c in at.iter() {
            self.dormer(along_x, c, y, e, 1, end);
            if self.r.next_boolean() { self.dormer(along_x, c, y, a, -1, end); }
        }
    }
    pub fn dormer(&self, along_x: bool, c: i32, y: i32, e: i32, way: i32, end: i32) {
        let f: i32 = if along_x { 0 } else { 2 };
        let face: i32 = e - way;
        self.put(along_x, c - 1, y + 1, face, end);
        self.put(along_x, c + 1, y + 1, face, end);
        self.put(along_x, c, y + 1, face, Blueprint::sh(Blocks::GLASS, if along_x { Blocks::S_PANEL_X } else { Blocks::S_PANEL_Z }));
        self.put(along_x, c, y + 2, face, end);
        for k in 0..2 {
            let v: i32 = e - k * way;
            let t: i32 = if k == 0 { self.trim.get() } else { self.roof.get() };
            self.put(along_x, c - 1, y + 2, v, Blueprint::sh(t, Blocks::S_SLOPE + f));
            self.put(along_x, c + 1, y + 2, v, Blueprint::sh(t, Blocks::S_SLOPE + f + 1));
            self.put(along_x, c, y + 3, v, Blueprint::sh(t, Blocks::S_SLAB));
        }
        self.put(along_x, c, y + 3, e - 2 * way, Blueprint::sh(self.roof.get(), Blocks::S_SLAB));
    }
    pub fn put(&self, along_x: bool, u: i32, y: i32, v: i32, voxel: i32) {
        if along_x { self.b.peek().set(u, y, v, voxel); } else { self.b.peek().set(v, y, u, voxel); }
    }
    /// Four slopes that meet in a ridge or a point, or stop after some rings.
    pub fn hip(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, over: i32, rings: i32) {
        for k in -over..rings {
            let a: i32 = x0 + k;
            let e: i32 = x1 - k;
            let c: i32 = z0 + k;
            let g: i32 = z1 - k;
            let yy: i32 = y + k;
            if a > e || c > g { break; }
            if a == e || c == g {
                for z in c..=g {
                    for x in a..=e { self.b.peek().set(x, yy, z, Blueprint::sh(self.roof.get(), Blocks::S_SLAB)); }
                }
                break;
            }
            for x in a..=e {
                self.b.peek().set(x, yy, c, Blueprint::sh(self.roof.get(), if x == a { Blocks::S_CORNER } else if x == e { Blocks::S_CORNER
                    + 1 } else { Blocks::S_SLOPE + 2 }));
                self.b.peek().set(x, yy, g, Blueprint::sh(self.roof.get(), if x == a { Blocks::S_CORNER + 3 } else if x == e { Blocks::S_CORNER
                    + 2 } else { Blocks::S_SLOPE + 3 }));
            }
            for z in c + 1..g {
                self.b.peek().set(a, yy, z, Blueprint::sh(self.roof.get(), Blocks::S_SLOPE));
                self.b.peek().set(e, yy, z, Blueprint::sh(self.roof.get(), Blocks::S_SLOPE + 1));
                if k >= 0 {
                    for x in a + 1..e { self.b.peek().set(x, yy, z, Blocks::AIR); }
                }
            }
        }
    }
    /// The wide, upturned lower edge of a pagoda roof.
    pub fn eaves(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        for x in x0 - 2..=x1 + 2 {
            for z in z0 - 2..=z1 + 2 {
                let ex: bool = x == x0 - 2 || x == x1 + 2;
                let ez: bool = z == z0 - 2 || z == z1 + 2;
                if !ex && !ez { continue; }
                self.b.peek().set(x, y - 1, z, Blueprint::sh(self.roof.get(), Blocks::S_SLAB));
                if ex && ez {
                    self.b.peek().set(x, y - 1, z, Blueprint::sh(self.trim.get(), Blocks::S_SLAB_TOP));
                    self.b.peek().set(x, y, z, Blueprint::sh(self.roof.get(), Blocks::S_SLAB));
                }
            }
        }
    }
    pub fn flat(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        let rim: i32 = if self.roof.get() == Blocks::ROOF_TEAL { Blocks::BR_SAND } else { self.wall.get() };
        self.b.peek().fill(x0, y, z0, x1, y, z1, rim);
        self.b.peek().fill(x0 + 1, y, z0 + 1, x1 - 1, y, z1 - 1, self.floor.get());
        for x in x0..=x1 {
            for z in z0..=z1 {
                if x == x0 || x == x1 || z == z0 || z == z1 {
                    self.b.peek().set(x, y + 1, z, if (x == x0 || x == x1) && (z == z0 || z == z1) { self.post.get() } else if x
                        + z & 1 == 0 { Blueprint::sh(rim, Blocks::S_SLAB) } else { Blueprint::sh(rim, Blocks::S_SLAB) });
                }
            }
        }
        for x in (x0 + 1..x1).step_by(2) { self.b.peek().set(x, y - 1, z1 + 1, Blueprint::sh(Blocks::P_PALM, Blocks::S_SLAB_TOP)); }
    }
    pub fn dome(&self, cx: i32, cz: i32, q: i32, y: i32, id: i32) {
        let o: f64 = (q as f64 + 0.35) * (q as f64 + 0.35);
        let i: f64 = (q as f64 - 0.95) * (q as f64 - 0.95);
        let l: List<Arr<i32>> = List::new();
        for dy in 0..=q {
            for dz in -q..=q {
                for dx in -q..=q {
                    let d: f64 = (dx * dx + dz * dz) as f64 + (dy * dy) as f64 * 1.02;
                    if d >= o { continue; }
                    if d < i { self.b.peek().set(cx + dx, y + dy, cz + dz, Blocks::AIR); } else {
                        self.b.peek().set(cx + dx, y + dy, cz + dz, id);
                        l.add(arr![cx + dx, y + dy, cz + dz]);
                    }
                }
            }
        }
        self.bevel(&l, id);
        self.b.peek().set(cx, y + q + 1, cz, Blueprint::sh(Blocks::M_GOLD, Blocks::S_PILLAR));
    }
    /// A pointed round roof; steep ones are for wizards.
    pub fn cone(&self, cx: i32, cz: i32, q: f64, y: i32, step: f64, id: i32, tip: i32) {
        let l: List<Arr<i32>> = List::new();
        let mut k: i32 = 0;
        {
            let mut a: f64 = q + 1.3;
            while a > 0.3 {
                let n: i32 = a.ceil() as i32;
                for dz in -n..=n {
                    for dx in -n..=n {
                        let d: f64 = hypot(dx as f64, dz as f64);
                        if d >= a { continue; }
                        if d < a - max(1.5, step + 0.6) {
                            if k > 0 { self.b.peek().set(cx + dx, y - 1 + k, cz + dz, Blocks::AIR); }
                        } else if k > 0 || d > q + 0.3 {
                            self.b.peek().set(cx + dx, y - 1 + k, cz + dz, id);
                            l.add(arr![cx + dx, y - 1 + k, cz + dz]);
                        }
                    }
                }
                a -= step;
                k += 1;
            }
        }
        self.bevel(&l, id);
        if tip != 0 { self.b.peek().set(cx, y - 1 + k, cz, tip); }
    }
    pub fn open(&self, x: i32, y: i32, z: i32) -> bool { self.b.peek().get(x, y, z) == Blocks::AIR }
    /// Cuts the steps of a stepped roof into slopes.
    pub fn bevel(&self, l: &List<Arr<i32>>, id: i32) {
        let c: List<Arr<i32>> = List::new();
        for q in l.iter() {
            let x: i32 = q[0];
            let y: i32 = q[1];
            let z: i32 = q[2];
            if !self.open(x, y + 1, z) { continue; }
            let w: bool = self.open(x - 1, y, z);
            let e: bool = self.open(x + 1, y, z);
            let n: bool = self.open(x, y, z - 1);
            let o: bool = self.open(x, y, z + 1);
            let m: i32 = (if w { 1 } else { 0 }) + (if e { 1 } else { 0 }) + (if n { 1 } else { 0 }) + (if o { 1 } else { 0 });
            let f: i32 = if m == 1 {
                if w { Blocks::S_SLOPE } else if e { Blocks::S_SLOPE + 1 } else if n { Blocks::S_SLOPE + 2 } else { Blocks::S_SLOPE + 3 }
            } else if m == 2 && w != e {
                if w { if n { Blocks::S_CORNER } else { Blocks::S_CORNER + 3 } } else if n { Blocks::S_CORNER + 1 } else { Blocks::S_CORNER + 2 }
            } else if m == 0 { Blocks::S_CUBE } else { Blocks::S_SLAB };
            c.add(arr![x, y, z, Blueprint::sh(id, f)]);
        }
        for q in c.iter() { self.b.peek().set(q[0], q[1], q[2], q[3]); }
    }
    // ------------------------------------------------------------ inside
    /// What stands in a workshop; the first thing is the one the keeper works at.
    pub fn trade(&self, j: Job) -> Arr<i32> {
        match j {
            Job::BAKER => {
                arr![Props::BREAD, Blocks::FURNACE, Props::SACKS, Home::id(&s!("Bakers Island")), Home::id(&s!("Butter Churn"))]
            }
            Job::TAILOR => {
                arr![Props::LOOM, Props::DUMMY, Home::id(&s!("Spindle Wheel")), Props::DUMMY, Home::id(&s!("Lavender Press"))]
            }
            Job::CARPENTER => { arr![Blocks::BENCH, Props::LOGPILE, Props::TABLE, Props::CHAIR, Props::CRATE] }
            Job::MASON => { arr![Props::GRINDSTONE, Props::CRATE, Props::VASES, Blocks::BENCH, Props::BARREL] }
            Job::HERBALIST => {
                arr![Props::CAULDRON, Home::id(&s!("Herbalists Table")), Props::SHRUB, Props::BOTTLES, Props::TABLE]
            }
            Job::HUNTER => {
                arr![Props::RACK, Home::id(&s!("Tanners Frame")), Props::TABLE, Blocks::CHEST, Home::id(&s!("Fletchers Rack"))]
            }
            Job::GUNSMITH => { arr![Blocks::BENCH, Props::RACK, Props::ANVIL, Props::RACK, Props::BARREL] }
            Job::JEWELLER => { arr![Props::TABLE, Blocks::CHEST, Blocks::SHELF, Props::CANDLES, Blocks::CHEST] }
            Job::FISHER => { arr![Props::BARREL, Props::FISHRACK, Props::SACKS, Props::TABLE, Props::CRATE] }
            Job::MINER => { arr![Props::GRINDSTONE, Props::CRATE, Props::BARREL, Props::CRATE, Blocks::FURNACE] }
            Job::FLORIST => { arr![Props::TABLE, Props::SHRUB, Props::FLOWERBOX, Props::SHRUB, Props::VASES] }
            Job::PAINTER => { arr![Props::EASEL, Props::EASEL, Blocks::SHELF, Props::TABLE, Props::EASEL] }
            Job::POTTER => { arr![Props::WHEEL, Props::VASES, Blocks::FURNACE, Props::VASES, Props::TABLE] }
            Job::BARD => { arr![Props::HARP, Props::LECTERN, Blocks::SHELF, Props::CHAIR, Props::BARREL] }
            Job::BEEKEEPER => { arr![Props::TABLE, Props::BARREL, Props::CANDLES, Props::CRATE, Blocks::SHELF] }
            Job::CANDLEMAKER => { arr![Props::CAULDRON, Props::CANDLES, Props::TABLE, Props::CANDLES, Props::BARREL] }
            Job::DOLLMAKER => { arr![Props::TABLE, Props::DOLLS, Props::WHEEL, Props::DOLLS, Blocks::FURNACE] }
            Job::SCRIBE => {
                arr![Props::LECTERN, Blocks::SHELF, Home::id(&s!("Clover Desk")), Blocks::SHELF, Home::id(&s!("Book Nook"))]
            }
            _ => { arr![Props::TABLE, Blocks::FURNACE, Props::CHAIR, Blocks::SHELF, Props::BARREL, Props::VASES] }
        }
    }
    pub fn dye(&self) -> i32 {
        if self.r.next_int_below(3) == 0 { self.dye_b.get() } else if self.r.next_int_below(3) == 0 { arr![0, 1, 2, 4, 6,
            8][self.r.next_int_below(6)] } else { self.dye_a.get() }
    }
    /// One thing against a wall, looking to the given side. Tables get something on top, shelves go up the wall.
    pub fn thing(&self, mut id: i32, x: i32, y: i32, z: i32, side: i32) {
        id = self.alt(id);
        if !Props::is(id) {
            self.b.peek().set(x, y, z, id);
            if id == Blocks::SHELF {
                self.b.peek().set(x, y + 1, z, if self.r.next_int_below(3) == 0 { Blocks::LANTERN } else { Blocks::SHELF });
            }
            return;
        }
        self.b.peek().set(x, y, z, Props::at_3(id, side, self.dye()));
        if id == Props::TABLE || id == Props::CRATE || id == Props::BARREL && self.r.next_int_below(3) == 0 {
            let k: i32 = self.r.next_int_below(5);
            if k < 2 { self.b.peek().set(x, y + 1, z, Props::at(Props::CANDLES, side)); } else if k == 2 { self.b.peek().set(x, y + 1, z,
                Props::at_3(Props::VASES, side, self.dye())); } else if k == 3 { self.b.peek().set(x, y + 1, z, Blocks::LANTERN); }
        }
    }
    /// Next to something that is wider than its place there is no room.
    pub fn tight(&self, q: &Arr<i32>, y: i32) -> bool {
        for s in (-1..=1).step_by(2) {
            if Houses::wide(self.b.peek().get(q[0] + (if q[2] > 1 { s } else { 0 }), y, q[1] + (if q[2] > 1 { 0 } else { s })) & 255) { return true; }
        }
        false
    }
    /// Furnishes a room along its walls. The bed corner and the way in stay free. x and z are the inner cells; skipX is a column taken by the stairs.
    pub fn room(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, l: &Arr<i32>, skip_x: i32) {
        let cx: i32 = 0;
        if l.len() > 0 {
            self.thing(l[0], cx, y, z0, 3);
            self.p.peek().work.set(arr![cx, y, z0 + 1, 2]);
        }
        let at: List<Arr<i32>> = List::new();
        for k in 1..=x1 {
            if cx + k <= x1 { at.add(arr![cx + k, z0, 3]); }
            if cx - k > x0 { at.add(arr![cx - k, z0, 3]); }
        }
        for z in z0 + 1..=z1 {
            if x1 != skip_x { at.add(arr![x1, z, 0]); }
            if z > z0 + 1 { at.add(arr![x0, z, 1]); }
        }
        at.remove_if(|q: &Arr<i32>| skip_x != 99 && q[0] == skip_x || self.b.peek().get(q[0], y, q[1]) != Blocks::AIR);
        let mut n: i32 = 1;
        {
            let mut i: i32 = 0;
            while i < at.size() && n < l.len() {
                'c1: {
                    if at.size() - i > l.len() - n && self.r.next_int_below(3) == 0 { break 'c1; }
                    let q: Arr<i32> = at.get(i);
                    if self.tight(&q, y) { break 'c1; }
                    self.thing(l[rt::num::inc(&mut n)], q[0], y, q[1], q[2]);
                }
                i += 1;
            }
        }
        if z1 - z0 >= 4 && x1 - x0 >= 4 { self.b.peek().set(cx, y, z1 - 1, Props::at_3(Props::RUG, 3, self.dye())); }
        if self.b.peek().get(x0, y, z1) == Blocks::AIR {
            self.b.peek().set(x0, y, z1, Blueprint::sh(if self.post.get() < 80 || self.post.get() >= 90 { Blocks::LOG_OAK } else { self.post.get() },
                Blocks::S_FENCE)).set(x0, y + 1, z1, Blocks::LANTERN);
        }
    }
    pub fn beds(&self, j: Job, x0: i32, x1: i32, z0: i32, n: i32) {
        for i in 0..n {
            let z: i32 = z0 + i * 2;
            let x: i32 = x0;
            if self.b.peek().get(x, 0, z) != Blocks::AIR && self.b.peek().get(x, 0, z) != Blocks::BED { self.b.peek().set(x, 1, z, Blocks::AIR); }
            self.b.peek().set(x, 0, z, Blocks::BED);
            self.p.peek().beds.add(arr![x + 1, 0, z, 1]);
            if self.b.peek().get(x + 1, 0, z) != Blocks::AIR { self.b.peek().set(x + 1, 0, z, Blocks::AIR).set(x + 1, 1, z, Blocks::AIR); }
            self.p.peek().folk.add(if i == 0 { j } else if j == Job::VILLAGER && self.r.next_boolean() { Job::CHILD } else { Job::VILLAGER });
        }
    }
    /// A ladder to the upper floor, which is a small bedroom with a view.
    pub fn stairs(&self, x: i32, z: i32) {
        for y in 0..=3 { self.b.peek().set(x, y, z, Blocks::LADDER | 2_i32 << 8); }
        self.b.peek().set(x, 4, z, Blocks::AIR);
        let o: i32 = -x;
        self.b.peek().set(o, 4, z, Blocks::BED).set(o + 1, 4, z, Props::at_3(Props::VASES, 3, self.dye())).set(o, 4, z + 2, Blocks::CHEST).set(0, 4, z,
            Blocks::SHELF).set(0, 4, -3, Props::at_3(Props::RUG, 3, self.dye())).set(x, 4, -2, Props::at(Props::TABLE, 0)).set(x, 5, -2,
            Blocks::LANTERN).set(o, 4, -2, Props::at_3(Props::SHRUB, 1, self.dye()));
    }
    // ------------------------------------------------------------ outside
    /// Sign, lantern, flower boxes and sometimes an awning.
    pub fn front(&self, job: Job, x1: i32) { self.front_3(job, x1, false); }
    /// A little roof on two posts over the door.
    pub fn porch(&self) {
        for x in arr![-2, 2].iter() {
            for y in 0..2 {
                self.b.peek().set(x, y, 1, Blueprint::sh(if self.trim.get() == Blocks::P_PINE
                    || self.trim.get() == Blocks::BR_CLAY { Blocks::LOG_OAK } else { self.trim.get() }, Blocks::S_PILLAR));
            }
        }
        for z in 0..=2 {
            for m in 0..2 {
                let t: i32 = if z == 2 { self.trim.get() } else { self.roof.get() };
                let v: bool = self.eave.get() && z == 0;
                self.b.peek().set(if m == 0 { -2 } else { 2 }, 2, z, Blueprint::sh(t, if v { Blocks::S_VALLEY + 3 - m } else { Blocks::S_SLOPE
                    + m })).set(if m == 0 { -1 } else { 1 }, 3, z, Blueprint::sh(t, Blocks::S_SLOPE + m)).set(if m == 0 { -1 } else { 1 }, 2, z,
                    if z == 1 { Blueprint::sh(self.trim.get(), Blocks::S_SLAB_TOP) } else { Blocks::AIR });
            }
        }
        for z in 0..=2 {
            self.b.peek().set(0, 4, z, if z == 2 { Props::at(Props::FINIAL, 3) } else { Blueprint::sh(self.roof.get(), Blocks::S_SLAB) }).set(0, 3, z,
                if z == 1 { self.wall.get() } else { Blocks::AIR }).set(0, 2, z, if z == 1 { Blueprint::sh(self.trim.get(),
                Blocks::S_SLAB_TOP) } else { Blocks::AIR });
        }
        if self.eave.get() {
            self.b.peek().set(-1, 3, -1, Blueprint::sh(self.roof.get(), Blocks::S_VALLEY + 3)).set(1, 3, -1, Blueprint::sh(self.roof.get(), Blocks::S_VALLEY
                + 2)).set(0, 4, -1, Blueprint::sh(self.roof.get(), Blocks::S_SLAB));
        }
        for x in -2..=2 {
            for z in 0..=1 { self.b.peek().set(x, -1, z, self.base.get()); }
        }
    }
    /// A door on the upper floor that opens onto a small balcony.
    pub fn balcony(&self) {
        if self.b.peek().get(0, 5, 0) == Blocks::AIR { return; }
        Blueprint::door(self.b.peek(), 0, 4, 0, 3);
        for x in -2..=2 {
            self.b.peek().set(x, 3, 1, Blueprint::sh(self.floor.get(), Blocks::S_SLAB_TOP)).set(x, 4, 1, Props::at(Props::RAILING, 3));
        }
        for x in arr![-2, 2].iter() { self.b.peek().set(x, 2, 0, Props::at(Props::CORBEL, 3)); }
    }
    /// Firewood, tools and barrels under a lean-to beside the house.
    pub fn shed(&self, x1: i32, d: i32) {
        if self.r.next_int_below(5) < 2 || d < 7 { return; }
        let z0: i32 = -d + 1;
        let z1: i32 = z0 + 4;
        let k: Arr<i32> = arr![Props::LOGPILE, Props::LOGPILE, Props::BARREL, Props::CRATE, Props::HAY, Props::SACKS, Props::TROUGH];
        for z in z0..=z1 {
            let e: bool = z == z0 || z == z1;
            self.b.peek().set(x1 + 1, 2, z, Blueprint::sh(if e { self.trim.get() } else { self.roof.get() }, Blocks::S_SLOPE + 1)).set(x1 + 2, 1, z,
                Blueprint::sh(if e { self.trim.get() } else { self.roof.get() }, Blocks::S_SLOPE + 1));
            if e { self.b.peek().set(x1 + 2, 0, z, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)); }
            if self.b.peek().get(x1 + 1, 0, z) == Blocks::AIR && self.r.next_int_below(4) > 0 { self.b.peek().set(x1 + 1, 0, z,
                Props::at(k[self.r.next_int_below(k.len())], 1)); }
        }
        // a mat of reeds keeps the rain off, and nobody ever sweeps up there
        if self.s == Houses::st().FEN || self.s == Houses::st().STEPPE || self.s == Houses::st().GROVE || self.s == Houses::st().DESERT
            || self.own.peek().next_int_below(3) == 0 {
            for z in z0 + 1..z0 + 3 {
                if self.b.peek().get(x1 + 2, 0, z) == Blocks::AIR { self.b.peek().set(x1 + 2, 0, z, Props::at(Props::REEDWALL, 1)); }
            }
        }
        if self.own.peek().next_int_below(3) == 0 && self.b.peek().get(x1 + 1, 1, z0 + 1) == Blocks::AIR { self.b.peek().set(x1 + 1, 1, z0 + 1,
            Props::at(Props::WEB, 1)); }
    }
    // ------------------------------------------------------------ the finishing touches
    pub fn beam(&self, v: i32) -> bool {
        let id: i32 = v & 255;
        id == self.post.get() || id == self.trim.get()
    }
    /// Goes over the outside of a finished building: shutters and flower boxes, timber framing, ivy, plants along the walls, patched stone.
    pub fn dress(&self) {
        let frame: bool = self.s != Houses::st().DESERT && self.s != Houses::st().HILL;
        let shut: i32 = if self.r.next_int_below(3) == 0 { self.dye_b.get() } else { self.dye_a.get() };
        let mood: i32 = self.r.next_int_below(4);
        let all: List<Arr<i32>> = List::copy_all(&self.b.peek().cells);
        let low: List<Arr<i32>> = List::new();
        for c in all.iter() {
            if c[1] == 0 && Blocks::st().KIND[c[3] & 255] as i32 == Blocks::K_CUBE as i32 && c[3] >> 8 & 127 == Blocks::S_CUBE {
                for d in 0..4 {
                    if d != 3 && !self.b.peek().has(c[0] + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 }), 0, c[2]
                        + (if d == 2 { -1 } else { 0 })) { low.add(arr![c[0], c[2], d]); }
                }
            }
        }
        let ivy: i32 = if low.is_empty() { 0 } else if self.s == Houses::st().DESERT { 0 } else if self.s == Houses::st().GROVE
            || self.s == Houses::st().FEN { 2 + self.r.next_int_below(2) } else { self.r.next_int_below(3) };
        for i in 0_i32..ivy {
            let q: Arr<i32> = low.get(self.r.next_int_below(low.size()));
            let d: i32 = q[2];
            let n: i32 = 1 + self.r.next_int_below(2);
            let top: i32 = 2 + self.r.next_int_below(5);
            for w in -n..=n {
                let x: i32 = q[0] + (if d > 1 { w } else { 0 });
                let z: i32 = q[1] + (if d < 2 { w } else { 0 });
                let ox: i32 = x + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 });
                let oz: i32 = z + (if d == 2 { -1 } else { 0 });
                {
                    let mut y: i32 = 0;
                    while y <= top - w.abs() - self.r.next_int_below(2) {
                        let v: i32 = self.b.peek().get(x, y, z);
                        if self.b.peek().has(ox, y, oz) || Blocks::st().KIND[v & 255] as i32 != Blocks::K_CUBE as i32 || v >> 8 & 127 != Blocks::S_CUBE
                            || v & 255 == Blocks::GLASS { break; }
                        self.b.peek().set(ox, y, oz, Props::at(Props::IVY, d));
                        y += 1;
                    }
                }
            }
        }
        if self.s != Houses::st().DESERT {
            for q in low.iter() {
                let d: i32 = q[2];
                let ox: i32 = q[0] + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 });
                let oz: i32 = q[1] + (if d == 2 { -1 } else { 0 });
                if self.r.next_int_below(3) == 0 && !self.b.peek().has(ox, 0, oz) {
                    self.b.peek().set(ox, 0, oz, arr![Blocks::FERN, Blocks::FERN, Blocks::FL_RED, Blocks::FL_WHITE, Blocks::FL_BLUE,
                        Blocks::FL_YELLOW][self.r.next_int_below(6)]);
                }
            }
        }
        for c in all.iter() {
            let x: i32 = c[0];
            let y: i32 = c[1];
            let z: i32 = c[2];
            let v: i32 = c[3];
            let id: i32 = v & 255;
            let form: i32 = v >> 8 & 127;
            if y < 0 { continue; }
            if y < 1 && id == self.base.get() && form == Blocks::S_CUBE && self.r.next_int_below(4) == 0 {
                self.b.peek().set(x, y, z, if self.base.get() == Blocks::COBBLE { Blocks::BR_STONE } else if self.base.get() == Blocks::BR_STONE { if self.r.next_boolean() { Blocks::BR_MOSSY } else { Blocks::COBBLE } } else if self.base.get() == Blocks::BR_SLATE { Blocks::BR_STONE } else if self.base.get() == Blocks::BR_MOSSY { Blocks::COBBLE } else { self.base.get() });
            }
            let pane: bool = id == Blocks::GLASS && (form == Blocks::S_PANEL_X || form == Blocks::S_PANEL_Z);
            let plain: bool = frame && form == Blocks::S_CUBE && (id == Blocks::PLASTER || id == Blocks::WOOL && self.s == Houses::st().STEPPE);
            if !pane && !plain { continue; }
            for d in 0..4 {
                let ox: i32 = x + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 });
                let oz: i32 = z + (if d == 2 { -1 } else if d == 3 { 1 } else { 0 });
                if self.b.peek().has(ox, y, oz) { continue; }
                if pane {
                    if (form == Blocks::S_PANEL_X) == (d > 1) && self.s != Houses::st().DESERT && !(self.s == Houses::st().HILL && mood == 0) {
                        self.b.peek().set(ox, y, oz, Props::at_3(if y > 3 && mood != 1 || mood == 2 { Props::WINDOWBOX } else { Props::SHUTTERS }, d, if y > 3
                            && mood != 1 || mood == 2 { arr![1, 3, 8, 10][self.r.next_int_below(4)] } else { shut }));
                    }
                    continue;
                }
                let tx: i32 = if d == 3 { 1 } else if d == 2 { -1 } else { 0 };
                let tz: i32 = if d == 0 { 1 } else if d == 1 { -1 } else { 0 };
                let l: i32 = self.b.peek().get(x - tx, y, z - tz);
                let q: i32 = self.b.peek().get(x + tx, y, z + tz);
                let glass: bool = l & 255 == Blocks::GLASS || q & 255 == Blocks::GLASS;
                let row: i32 = y & 3;
                let o: i32 = if y < 3 { if !glass && row > 0 && x + z & 1 == 0 { Props::STUD } else { 0 } } else if row == 0 { Props::BRACE } else if self.beam(l) { Props::BRACE_R } else if self.beam(q) { Props::BRACE_L } else if !glass && x + z & 1 == 0 { Props::STUD } else { 0 };
                if o != 0 { self.b.peek().set(ox, y, oz, Props::at(o, d)); }
            }
        }
    }
    pub fn front_3(&self, job: Job, x1: i32, porch: bool) {
        if job.sign.get() >= 0 {
            if porch { self.b.peek().set(2, 1, 2, Props::at_3(Props::SIGN, 3, job.sign.get())); } else if Blocks::st().KIND[self.b.peek().get(2, 2,
                0) & 255] as i32 == Blocks::K_AIR as i32 { self.b.peek().set(2, 2, 0, Props::at_3(Props::SIGN, 3,
                job.sign.get())); } else { self.b.peek().set(x1, 1, 0, Props::at_3(Props::SIGN, 3, job.sign.get())); }
        }
        self.b.peek().set(-2, 0, 0, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)).set(-2, 1, 0,
            if self.own.peek().next_int_below(if self.s == Houses::st().PINE || self.s == Houses::st().STEPPE || self.s == Houses::st().GROVE
            || self.s == Houses::st().FEN { 2 } else { 4 }) == 0 { Blocks::TORCH } else { Blocks::LANTERN });
        let k: i32 = self.r.next_int_below(3);
        for x in arr![-x1 + 1, x1 - 1].iter() {
            let x: i32 = x;
            if x.abs() >= 2 && self.b.peek().get(x, 0, 0) == Blocks::AIR {
                self.b.peek().set(x, 0, 0, if k == 0 { Props::at(Props::BARREL, 3) } else { Props::at_3(if k == 1 { Props::SHRUB } else { Props::FLOWERBOX },
                    3, self.dye()) });
            }
        }
        if !porch && job.kind.get() < 3 && self.r.next_int_below(3) == 0 {
            for x in -1..=1 {
                self.b.peek().set(x, 2, 0, Blueprint::sh(if x & 1 == 0 { Blocks::WOOL } else { self.wool.get() }, Blocks::S_SLOPE + 3));
            }
        }
    }
    /// The trade spills out beside the house.
    pub fn yard(&self, job: Job, x1: i32, d: i32) {
        let x: i32 = x1 + 2;
        let z: i32 = -d / 2;
        let l: Arr<i32> = match job {
            Job::CARPENTER => { arr![Props::LOGPILE, Props::LOGPILE, Props::CRATE] }
            Job::FISHER => { arr![Props::FISHRACK, Props::FISHRACK, Props::BARREL] }
            Job::BEEKEEPER => { arr![Props::HIVE, Props::HIVE, Props::HIVE] }
            Job::MASON => { arr![Props::CRATE, Props::GRINDSTONE, Props::VASES] }
            Job::MINER => { arr![Props::CRATE, Props::BARREL, Props::LOGPILE] }
            Job::POTTER => { arr![Props::VASES, Props::VASES, Props::VASES] }
            Job::FLORIST => { arr![Props::FLOWERBOX, Props::FLOWERBOX, Props::FLOWERBOX] }
            Job::HUNTER => { arr![Props::FISHRACK, Props::LOGPILE, Props::BONEPILE] }
            Job::BAKER => { arr![Props::SACKS, Props::LOGPILE] }
            _ => { if self.r.next_int_below(3) == 0 { arr![Props::LOGPILE] } else { Arr::<i32>::new(0) } }
        };
        for i in 0..l.len() { self.b.peek().set(x1 + 1, 0, z - 1 + i, Props::at_3(l[i], 1, self.dye())); }
        let gz: i32 = z + l.len() + 1;
        if self.own.peek().next_int_below(10) < 6 && gz < 0 && self.b.peek().get(x1 + 1, 0, gz) == Blocks::AIR && self.b.peek().get(x1 + 1, 0,
            gz - 1) == Blocks::AIR {
            self.b.peek().set(x1 + 1, 0, gz, Props::at(if job == Job::BEEKEEPER { Home::id(&s!("Bee Bath")) } else if job == Job::FISHER { Home::id(&s!("Otter Dock")) } else if job == Job::FARMER { self.one(&arr![s!("Duck House"), s!("Berry Barrow"), s!("Apple Arbor")]) } else {
                self.one(&arr![s!("Berry Barrow"), s!("Bee Bath"), s!("Pigeon Loft"), s!("Garden Swing"), s!("Duck House"), s!("Apple Arbor"),
                    s!("Moonflower Lantern")])
            }, 1));
        }
    }
    // ------------------------------------------------------------ round houses, towers
    pub fn in_(x: i32, z: i32, q: i32) -> bool { ((x * x + z * z) as f64) < (q as f64 + 0.45) * (q as f64 + 0.45) }
    pub fn drum(&self, q: i32, cz: i32, y0: i32, y1: i32, id: i32, ground: i32) {
        for y in y0..=y1 {
            for z in -q..=q {
                for x in -q..=q {
                    if !Houses::in_(x, z, q) { continue; }
                    let edge: bool = !Houses::in_(x - 1, z, q) || !Houses::in_(x + 1, z, q) || !Houses::in_(x, z - 1, q) || !Houses::in_(x, z + 1, q);
                    self.b.peek().set(x, y, cz + z, if edge { if y == y0 && ground != 0 { ground } else { id } } else { Blocks::AIR });
                }
            }
        }
    }
    pub fn disc(&self, q: i32, cz: i32, y: i32, rim: i32, id: i32) {
        for z in -q..=q {
            for x in -q..=q {
                if Houses::in_(x, z, q) {
                    let edge: bool = !Houses::in_(x - 1, z, q) || !Houses::in_(x + 1, z, q) || !Houses::in_(x, z - 1, q) || !Houses::in_(x, z + 1, q);
                    self.b.peek().set(x, y, cz + z, if edge { rim } else { id });
                }
            }
        }
    }
    pub fn round(&self, job: Job, q: i32, f: Roof) -> Ref<Plan> {
        self.begin(job, &job.title);
        let cz: i32 = -q - 1;
        self.disc(q, cz, -1, self.base.get(), self.floor.get());
        self.drum(q, cz, 0, 2, self.wall.get(), self.base.get());
        self.cone(0, cz, q as f64, 3, if self.s == Houses::st().STEPPE { 1.6 } else { 1. }, self.roof.get(),
            if self.s == Houses::st().STEPPE { Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE) } else { Blueprint::sh(self.roof.get(), Blocks::S_PILLAR) });
        Blueprint::door(self.b.peek(), 0, 0, -1, 3);
        self.pane(-q, 1, cz, false);
        self.pane(q, 1, cz, false);
        self.pane(0, 1, cz - q, true);
        let l: Arr<i32> = self.trade(job);
        let k: i32 = q - 1;
        self.thing(l[0], 0, 0, cz - k, 3);
        self.p.peek().work.set(arr![0, 0, cz - k + 1, 2]);
        if l.len() > 1 { self.thing(l[1], k, 0, cz, 0); }
        if l.len() > 2 { self.thing(l[2], k, 0, cz + 1, 0); }
        if l.len() > 3 { self.thing(l[3], 2, 0, cz - k + 1, 3); }
        self.b.peek().set(0, 0, cz + 1, Props::at_3(Props::RUG, 3, self.dye()));
        self.b.peek().set(-2, 0, cz + 2, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)).set(-2, 1, cz + 2, Blocks::LANTERN);
        self.beds(job, -k, k, cz, 1);
        self.front(job, q);
        self.done(q + 1, 2 * q + 2)
    }
    /// The enchanter's tower: study, library and a room full of light under a steep roof.
    pub fn spire(&self) -> Ref<Plan> {
        self.begin(Job::ENCHANTER, &s!("Enchanter's Tower"));
        let q: i32 = 4;
        let cz: i32 = -5;
        let top: i32 = 14 + self.r.next_int_below(3);
        let stone: i32 = if self.s == Houses::st().DESERT { Blocks::BR_SAND } else if self.s == Houses::st().BLOSSOM { Blocks::MARBLE } else { Blocks::BR_SLATE };
        self.roof.set(if self.r.next_boolean() { Blocks::ROOF_BLUE } else { Blocks::ROOF_TEAL });
        self.disc(q, cz, -1, stone, self.floor.get());
        self.drum(q, cz, 0, top - 1, stone, Blocks::BR_STONE);
        for y in (5..top - 2).step_by(5) {
            self.disc(q, cz, y, Blocks::RUNESTONE, self.floor.get());
            for a in arr![arr![-q, 0], arr![q, 0], arr![0, -q]].iter() {
                self.pane(a[0], y + 2, cz + a[1], a[0] == 0);
                self.pane(a[0], y + 3, cz + a[1], a[0] == 0);
            }
            self.pane(0, y + 2, cz + q, true);
        }
        self.disc(q, cz, top, Blocks::RUNESTONE, Blocks::RUNESTONE);
        self.cone(0, cz, q as f64, top + 1, 0.62, self.roof.get(), Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        for y in 0..top {
            self.b.peek().set(0, y, cz - q, stone);
            self.b.peek().set(0, y, cz - q + 1, if y <= (top - 3) / 5 * 5 { Blocks::LADDER | 2_i32 << 8 } else { Blocks::AIR });
        }
        Blueprint::door(self.b.peek(), 0, 0, -1, 3);
        self.pane(-q, 2, cz, false);
        self.pane(q, 2, cz, false);
        self.b.peek().set(2, 0, cz - 1, Props::at(Props::ALTAR, 0));
        self.p.peek().work.set(arr![1, 0, cz - 1, 1]);
        self.b.peek().set(3, 0, cz + 1, Props::at(Props::BOTTLES, 0)).set(-2, 0, cz + 2, Props::at(Props::CAULDRON, 1)).set(2, 0, cz + 2,
            Props::at(Props::CANDLES, 0)).set(0, 0, cz + 1, Props::at_3(Props::RUG, 3, 5));
        for y in (6..top - 2).step_by(5) {
            self.b.peek().set(3, y, cz, Blocks::SHELF).set(3, y + 1, cz, Blocks::SHELF).set(3, y, cz + 1, Blocks::SHELF).set(-3, y, cz, Blocks::SHELF).set(-3,
                y + 1, cz, Blocks::SHELF).set(-3, y, cz - 1, Blocks::SHELF).set(0, y, cz + 2, Props::at_3(Props::LECTERN, 2, 5)).set(2, y, cz + 2,
                Props::at(Props::CANDLES, 0)).set(-2, y, cz + 2, if y > 6 { Blocks::CRYSTAL_PINK | Blocks::PLACED } else { Props::at(Props::TELESCOPE, 3) });
        }
        self.beds(Job::ENCHANTER, -3, 3, cz - 1, 1);
        self.b.peek().set(2, 2, 0, Props::at_3(Props::SIGN, 3, 2)).set(-2, 0, 0, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
        self.done(q + 1, 2 * q + 2)
    }
    pub fn observatory(&self) -> Ref<Plan> {
        self.begin(Job::STARGAZER, &s!("Observatory"));
        let q: i32 = 4;
        let cz: i32 = -5;
        self.roof.set(Blocks::ROOF_BLUE);
        self.disc(q, cz, -1, self.base.get(), self.floor.get());
        self.drum(q, cz, 0, 7, Blocks::BR_STONE, self.base.get());
        self.disc(q, cz, 4, self.post.get(), self.floor.get());
        self.disc(q, cz, 8, Blocks::BR_STONE, Blocks::P_OAK);
        self.drum(q, cz, 9, 9, Blueprint::sh(Blocks::BR_STONE, Blocks::S_SLAB), 0);
        for y in 0..=8 { self.b.peek().set(0, y, cz - q + 1, Blocks::LADDER | 2_i32 << 8); }
        Blueprint::door(self.b.peek(), 0, 0, -1, 3);
        for y in arr![1, 6].iter() {
            self.pane(-q, y, cz, false);
            self.pane(q, y, cz, false);
        }
        self.pane(0, 6, cz + q, true);
        self.b.peek().set(0, 9, cz, Props::at(Props::TELESCOPE, 3)).set(2, 9, cz + 1, Props::at(Props::CANDLES, 3)).set(-2, 9, cz + 1,
            Props::at_3(Props::CHAIR, 1, 2));
        self.b.peek().set(2, 0, cz - 1, Props::at(Props::MAPTABLE, 0));
        self.p.peek().work.set(arr![1, 0, cz - 1, 1]);
        self.b.peek().set(3, 0, cz + 1, Blocks::SHELF).set(3, 1, cz + 1, Blocks::LANTERN).set(0, 0, cz + 1, Props::at_3(Props::RUG, 3, 2)).set(3, 5, cz,
            Blocks::SHELF).set(-3, 5, cz, Blocks::SHELF).set(-3, 6, cz, Blocks::SHELF).set(0, 5, cz + 2, Props::at_3(Props::LECTERN, 2, 2)).set(2, 5, cz + 2,
            Blocks::LANTERN);
        self.beds(Job::STARGAZER, -3, 3, cz - 1, 1);
        self.front(Job::STARGAZER, q);
        self.done(q + 1, 2 * q + 2)
    }
    pub fn windmill(&self) -> Ref<Plan> {
        self.begin(Job::MILLER, &s!("Windmill"));
        let cz: i32 = -5;
        self.disc(4, cz, -1, self.base.get(), self.floor.get());
        self.drum(4, cz, 0, 3, self.base.get(), 0);
        self.disc(4, cz, 4, self.post.get(), self.floor.get());
        self.drum(3, cz, 4, 9, Blocks::PLASTER, self.post.get());
        self.disc(3, cz, 4, self.post.get(), self.floor.get());
        self.roof.set(if self.s == Houses::st().DESERT { Blocks::ROOF_TEAL } else { Blocks::THATCH });
        self.cone(0, cz, 3., 10, 0.9, self.roof.get(), 0);
        Blueprint::door(self.b.peek(), 0, 0, -1, 3);
        for y in arr![2, 6].iter() {
            self.pane(if y > 4 { -3 } else { -4 }, y, cz, false);
            self.pane(if y > 4 { 3 } else { 4 }, y, cz, false);
        }
        self.b.peek().set(0, 8, cz + 4, Blocks::LOG_OAK).set(0, 8, cz + 5, Blueprint::sh(Blocks::M_COPPER, Blocks::S_PILLAR));
        for k in 1..=5 {
            let c: i32 = if k % 3 == 0 { Blueprint::sh(Blocks::WOOL_RED, Blocks::S_PANEL_X) } else { Blueprint::sh(Blocks::WOOL, Blocks::S_PANEL_X) };
            self.b.peek().set(k, 8, cz + 5, Blueprint::sh(Blocks::P_OAK, Blocks::S_PANEL_X)).set(-k, 8, cz + 5, Blueprint::sh(Blocks::P_OAK,
                Blocks::S_PANEL_X)).set(0, 8 + k, cz + 5, Blueprint::sh(Blocks::P_OAK, Blocks::S_PANEL_X)).set(0, 8 - k, cz + 5, Blueprint::sh(Blocks::P_OAK,
                Blocks::S_PANEL_X));
            if k > 1 {
                self.b.peek().set(k, 9, cz + 5, c).set(-k, 7, cz + 5, c).set(-1, 8 + k, cz + 5, c).set(1, 8 - k, cz + 5, c);
            }
        }
        self.b.peek().set(0, 0, cz, Props::at(Props::GRINDSTONE, 3));
        self.p.peek().work.set(arr![0, 0, cz + 1, 2]);
        self.b.peek().set(3, 0, cz, Props::at(Props::SACKS, 0)).set(3, 0, cz + 1, Props::at(Props::SACKS, 0)).set(2, 0, cz - 2, Props::at(Props::BARREL,
            0)).set(0, 0, cz - 3, Props::at(Props::HAY, 3)).set(-2, 0, cz + 2, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)).set(-2, 1, cz + 2,
            Blocks::LANTERN);
        self.beds(Job::MILLER, -3, 3, cz - 1, 1);
        self.b.peek().set(3, 0, 0, Props::at(Props::SACKS, 3)).set(-3, 0, 0, Props::at(Props::HAY, 3));
        self.p.set(self.done(6, 10));
        self.p.get()
    }
    pub fn watch(&self) -> Ref<Plan> {
        self.p.set(Plan::new());
        self.p.peek().job.set(Job::GUARD);
        self.b.set(self.p.peek().b.put(Blueprint::tower().rotated(0)));
        self.base.set(Blocks::BR_STONE);
        self.b.peek().set(-2, 0, -4, Blocks::BED).set(-2, 0, -5, Props::at(Props::RACK, 1)).set(2, 0, -3, Props::at(Props::BARREL, 0)).set(2, 7, -3,
            Props::at_3(Props::CHAIR, 0, self.dye_a.get())).set(2, 3, 0, Props::at_3(Props::BANNER, 3, self.dye_a.get())).set(-2, 3, 0,
            Props::at_3(Props::BANNER, 3, self.dye_a.get()));
        self.p.peek().beds.add(arr![-1, 0, -4, 1]);
        self.p.peek().folk.add(Job::GUARD);
        self.p.peek().work.set(arr![2, 0, 2, 3]);
        self.done(4, 8)
    }
    // ------------------------------------------------------------ trades with a building of their own
    /// An open forge under a roof on posts with the smith's home behind it.
    pub fn smithy(&self) -> Ref<Plan> {
        self.begin(Job::SMITH, &s!("Smithy"));
        if self.roof.get() == Blocks::THATCH { self.roof.set(Blocks::ROOF_BLUE); }
        let x1: i32 = 5;
        let x0: i32 = -5;
        let z0: i32 = -11;
        let mid: i32 = -6;
        self.b.peek().fill(x0, -1, z0, x1, -1, -1, Blocks::COBBLE);
        self.b.peek().fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, mid - 1, self.floor.get());
        Blueprint::walls(self.b.peek(), x0, x1, z0, mid, 0, 2, self.post.get(), self.base.get(), self.wall.get());
        self.b.peek().fill(x0, 0, mid + 1, x1, 2, -1, Blocks::AIR);
        for x in arr![x0, x1].iter() {
            for y in 0..3 { self.b.peek().set(x, y, -1, Blueprint::sh(self.post.get(), Blocks::S_PILLAR)); }
        }
        Blueprint::door(self.b.peek(), -2, 0, mid, 3);
        self.pane(1, 1, mid, true);
        self.pane(x0, 1, -9, false);
        self.pane(x1, 1, -9, false);
        self.pane(0, 1, z0, true);
        self.cover(x0, x1, z0, -1, 3, if self.s == Houses::st().DESERT { Roof::FLAT } else if self.s == Houses::st().BLOSSOM { Roof::PAGODA } else { Roof::GABLE }, self.wall.get());
        // the forge: a stone hearth with a tall chimney
        for y in 0..3 {
            self.b.peek().set(4, y, -5, Blocks::BR_STONE).set(5, y, -5, Blocks::BR_STONE).set(5, y, -4, Blocks::BR_STONE).set(5, y, -3, Blocks::BR_STONE);
        }
        self.b.peek().set(4, 0, -4, Blocks::FURNACE).set(4, 1, -4, Blocks::FURNACE);
        for y in 0..12 { self.b.peek().set(6, y, -4, Blocks::BR_STONE); }
        self.b.peek().set(6, 12, -4, Props::at(Props::BRAZIER, 3));
        // chains on a beam over the forge, for whatever is too hot or too heavy to hold
        for x in x0 + 1..x1 {
            if self.b.peek().get(x, 3, -4) == Blocks::AIR {
                self.b.peek().set(x, 3, -4, Blueprint::sh(if self.post.get() < 80 || self.post.get() > 89 { Blocks::LOG_OAK } else { self.post.get() },
                    Blocks::S_SLAB_TOP));
            }
        }
        for x in arr![-3, 0, 3].iter() { self.b.peek().set(x, 2, -4, Props::at(Props::CHAIN, 3)); }
        self.b.peek().set(1, 0, -3, Props::at(Props::ANVIL, 3));
        self.p.peek().work.set(arr![1, 0, -4, 3]);
        self.b.peek().set(3, 0, -2, Props::at(Props::TROUGH, 0)).set(-3, 0, -5, Props::at(Props::RACK, 3)).set(-4, 0, -5, Props::at(Props::RACK, 3)).set(-4, 0,
            -3, Props::at(Props::GRINDSTONE, 1)).set(-4, 0, -2, Props::at(Props::CRATE, 1)).set(-4, 1, -2, Blocks::LANTERN).set(5, 0, -2,
            Props::at(Props::LOGPILE, 1));
        self.b.peek().set(3, 0, -9, Props::at(Props::TABLE, 0)).set(3, 1, -9, Blocks::LANTERN).set(3, 0, -8, Props::at_3(Props::CHAIR, 2,
            self.dye_a.get())).set(1, 0, -10, Blocks::CHEST).set(-1, 0, -10, Blocks::SHELF).set(0, 0, -8, Props::at_3(Props::RUG, 3, self.dye_a.get()));
        self.beds(Job::SMITH, -4, 4, -10, 1);
        self.b.peek().set(0, 2, 0, Props::at_3(Props::SIGN, 3, 0));
        self.done(7, 12)
    }
    pub fn barn(&self) -> Ref<Plan> {
        self.begin(Job::FARMER, &s!("Farm"));
        if self.s == Houses::st().VALE {
            self.wall.set(Blocks::WOOL_RED);
            self.wall.set(Blocks::P_OAK);
            self.roof.set(if self.r.next_boolean() { Blocks::ROOF_RED } else { Blocks::THATCH });
        }
        let w: i32 = 11;
        let d: i32 = 9;
        self.shell(w, d, 1, if self.s == Houses::st().DESERT { Roof::FLAT } else { Roof::GABLE });
        self.room(-4, 4, -8, -2, 0, &arr![Props::TABLE, Blocks::FURNACE, Props::SACKS, Props::BARREL, Props::CHAIR, Blocks::SHELF], 99);
        self.beds(Job::FARMER, -4, 4, -8, 2);
        self.front(Job::FARMER, 5);
        self.b.peek().set(4, 0, 0, Props::at(Props::HAY, 3)).set(3, 0, 0, Props::at(Props::HAY, 3)).set(4, 1, 0, Props::at(Props::HAY, 3)).set(-5, 0, 0,
            Props::at(Props::TROUGH, 3));
        self.done(6, 10)
    }
    pub fn inn(&self) -> Ref<Plan> {
        self.begin(Job::INNKEEPER, &s!("Inn"));
        let w: i32 = 13;
        let d: i32 = 11;
        let x1: i32 = 6;
        let f: Roof = self.s.shapes[0];
        self.shell(w, d, 2, f);
        // a bar across the back, tables in front
        for x in -2..=3 {
            self.b.peek().set(x, 0, -8, if x == 0 { Props::at(Props::BREAD, 3) } else { Props::at(Props::TABLE, 3) });
        }
        self.b.peek().set(2, 1, -8, Props::at(Props::CANDLES, 3)).set(-2, 1, -8, Props::at_3(Props::VASES, 3, self.dye_a.get()));
        for x in 0..=4 {
            self.b.peek().set(x, 0, -10, if x == 2 { Props::at(Props::BOTTLES, 3) } else { Props::at(Props::BARREL, 3) }).set(x, 1, -10,
                if x == 2 { Blocks::AIR } else if x == 0 { Blocks::LANTERN } else { Props::at(Props::BARREL, 3) });
        }
        self.p.peek().work.set(arr![1, 0, -9, 3]);
        for t in arr![arr![-4, -3], arr![4, -3], arr![4, -5], arr![-4, -6]].iter() {
            self.b.peek().set(t[0], 0, t[1], Props::at(Props::TABLE, 3)).set(t[0], 1, t[1],
                if self.r.next_boolean() { Blocks::LANTERN } else { Props::at(Props::CANDLES, 3) });
            self.b.peek().set(t[0] - 1, 0, t[1], Props::at_3(Props::CHAIR, 1, self.dye_a.get())).set(t[0] + 1, 0, t[1], Props::at_3(Props::CHAIR, 0,
                self.dye_a.get()));
        }
        self.b.peek().set(0, 0, -4, Props::at_3(Props::RUG, 3, self.dye_a.get())).set(0, 0, -3, Props::at_3(Props::RUG, 3, self.dye_a.get())).set(5, 0, -8,
            Blocks::FURNACE).set(5, 1, -8, Blocks::FURNACE);
        for y in 0..=3 { self.b.peek().set(-5, y, -9, Blocks::LADDER | 2_i32 << 8).set(-5, y, -10, self.wall.get()); }
        self.b.peek().set(-5, 4, -9, Blocks::AIR);
        for x in (-3..=3).step_by(2) {
            self.b.peek().set(x, 4, -10, Blocks::BED).set(x + 1, 4, -10, Blocks::CHEST).set(x, 4, -8, Props::at_3(Props::RUG, 3, self.dye()));
        }
        self.b.peek().set(5, 4, -2, Blocks::LANTERN).set(-5, 4, -2, Blocks::LANTERN).set(5, 4, -6, Blocks::SHELF).set(5, 5, -6, Blocks::SHELF);
        self.b.peek().set(-3, 0, -10, Blocks::BED);
        self.p.peek().beds.add(arr![-3, 0, -9, 3]);
        self.p.peek().folk.add(Job::INNKEEPER);
        self.b.peek().set(-1, 0, -10, Blocks::AIR);
        self.front(Job::INNKEEPER, 6);
        self.b.peek().set(4, 0, 0, Props::at(Props::BARREL, 3)).set(5, 0, 0, Props::at(Props::BARREL, 3)).set(5, 1, 0, Props::at(Props::BARREL, 3));
        self.done(7, 12)
    }
    /// A market stall under a striped awning; a tent for a travelling merchant stands behind the counter.
    pub fn stall(&self, job: Job, tent: bool) -> Ref<Plan> {
        self.begin(job, &s!("Market Stall"));
        let a: i32 = if tent { self.wool.get() } else { arr![Blocks::WOOL_RED, Blocks::WOOL_BLUE, Blocks::WOOL_GOLD][self.r.next_int_below(3)] };
        let d: i32 = if tent { 5 } else { 3 };
        self.b.peek().fill(-2, 0, -d, 2, 2, -1, Blocks::AIR);
        self.b.peek().fill(-2, -1, -d, 2, -1, -1, Blocks::P_OAK);
        for x in arr![-2, 2].iter() {
            for z in arr![-1, -d].iter() {
                for y in 0..2 { self.b.peek().set(x, y, z, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)); }
            }
        }
        for x in -2..=2 {
            let c: i32 = if x & 1 == 0 { a } else { Blocks::WOOL };
            self.b.peek().set(x, 2, -1, Blueprint::sh(c, Blocks::S_SLOPE + 3));
            {
                let mut z: i32 = -2;
                while z > -d {
                    self.b.peek().set(x, 3, z, Blueprint::sh(c, Blocks::S_SLAB));
                    z -= 1;
                }
            }
            self.b.peek().set(x, 2, -d, Blueprint::sh(c, Blocks::S_SLOPE + 2));
        }
        self.b.peek().set(-1, 0, -1, Props::at_3(Props::GOODS, 3, self.dye())).set(1, 0, -1, Props::at_3(Props::GOODS, 3, self.dye())).set(0, 0, -1,
            Props::at_3(Props::GOODS, 3, self.r.next_int_below(16)));
        if tent {
            for z in -4..=-3 {
                self.b.peek().set(-2, 0, z, Blueprint::sh(a, Blocks::S_PANEL_Z)).set(-2, 1, z, Blueprint::sh(a, Blocks::S_PANEL_Z));
            }
            for x in -1..=1 {
                self.b.peek().set(x, 0, -5, Blueprint::sh(a, Blocks::S_PANEL_X)).set(x, 1, -5, Blueprint::sh(a, Blocks::S_PANEL_X));
            }
            self.b.peek().set(-1, 0, -4, Blocks::BED).set(1, 0, -4, Blocks::CHEST).set(1, 0, -3, Blocks::LANTERN);
            self.p.peek().beds.add(arr![0, 0, -4, 3]);
            self.p.peek().folk.add(job);
        }
        self.p.peek().work.set(arr![0, 0, -2, 3]);
        self.b.peek().set(2, 2, 0, Props::at_3(Props::SIGN, 3, if job.sign.get() < 0 { 15 } else { job.sign.get() }));
        self.done(3, d)
    }
    // ------------------------------------------------------------ gates, towers and the guards' quarters
    /// What a town's walls are made of.
    pub fn masonry(&self) {
        self.wall.set(if self.s == Houses::st().HILL { Blocks::BR_SLATE } else if self.s == Houses::st().DESERT { Blocks::BR_SAND } else if self.s == Houses::st().BLOSSOM { Blocks::PLASTER } else if self.s == Houses::st().FEN || self.s == Houses::st().GROVE { Blocks::BR_MOSSY } else if self.s == Houses::st().STEPPE { Blocks::BR_CLAY } else if self.s == Houses::st().PINE { Blocks::COBBLE } else { Blocks::BR_STONE });
        self.base.set(if self.s == Houses::st().BLOSSOM { Blocks::BR_STONE } else if self.s == Houses::st().HILL { Blocks::BR_STONE } else if self.s == Houses::st().DESERT { Blocks::BR_CLAY } else { Blocks::COBBLE });
        self.roof.set(if self.s == Houses::st().DESERT || self.s == Houses::st().BLOSSOM
            || self.s == Houses::st().GROVE { Blocks::ROOF_TEAL } else if self.s == Houses::st().HILL { Blocks::ROOF_BLUE } else if self.s == Houses::st().VALE { Blocks::ROOF_RED } else { Blocks::THATCH });
    }
    /// A gate; the road runs along z and leaves towards +z. The origin is the middle of the passage.
    pub fn gate(&self, level: i32) -> Ref<Plan> {
        self.begin(Job::GUARD, &s!("Gate"));
        self.masonry();
        if level == 2 {
            self.b.peek().fill(-7, -1, -2, 7, -1, 2, self.base.get());
            for m in arr![-1, 1].iter() {
                let a: i32 = if m < 0 { -7 } else { 3 };
                let e: i32 = a + 4;
                for y in 0..=8 {
                    for z in -2..=2 {
                        for x in a..=e {
                            let rim: bool = x == a || x == e || z == -2 || z == 2;
                            self.b.peek().set(x, y, z, if rim { if y == 0 { self.base.get() } else { self.wall.get() } } else if y == 4 { self.floor.get() } else if y == 8 { self.floor.get() } else { Blocks::AIR });
                        }
                    }
                }
                let c: i32 = a + 2;
                Blueprint::door(self.b.peek(), c, 0, -2, 2);
                for y in 0..=8 { self.b.peek().set(c + m, y, 1, Blocks::LADDER | 2_i32 << 8); }
                for y in 5..7 {
                    self.b.peek().set(if m < 0 { a } else { e }, y, 0, Blocks::AIR).set(if m < 0 { e } else { a }, y, 0, Blocks::AIR);
                }
                self.pane(c, 6, 2, true);
                self.pane(c, 6, -2, true);
                self.pane(c, 2, 2, true);
                if self.s == Houses::st().DESERT {
                    self.crown(a, e, -2, 2, 9);
                    self.dome(c, 0, 1, 9, Blocks::ROOF_TEAL);
                } else if self.s == Houses::st().HILL || self.s == Houses::st().VALE { self.crown(a, e, -2, 2, 9); } else {
                    self.b.peek().fill(a, 9, -2, e, 9, 2, Blocks::AIR);
                    for x in arr![a, e].iter() {
                        for z in arr![-2, 2].iter() {
                            self.b.peek().set(x, 9, z, Blueprint::sh(self.post.get(), Blocks::S_PILLAR)).set(x, 10, z, Blueprint::sh(self.post.get(),
                                Blocks::S_PILLAR));
                        }
                    }
                    self.hip(a, e, -2, 2, 11, 1, 99);
                }
                self.b.peek().set(c, if self.s == Houses::st().HILL || self.s == Houses::st().VALE { 9 } else { 14 }, 0, Props::at_3(Props::PENNANT, 1,
                    self.dye_a.get() | 0));
                self.b.peek().set(c, 4, 3, Props::at_3(Props::BANNER, 3, self.dye_a.get())).set(c - m, 1, 3, Props::at(Props::WALL_LAMP, 3));
            }
            for x in -2_i32..=2 {
                for z in -2_i32..=2 {
                    for y in 0..4 { self.b.peek().set(x, y, z, Blocks::AIR); }
                    self.b.peek().set(x, 4, z, if z.abs() == 2 { self.wall.get() } else { self.floor.get() });
                    if z.abs() == 2 {
                        self.b.peek().set(x, 5, z, self.wall.get());
                        if z == 2 && x & 1 == 0 { self.b.peek().set(x, 6, z, self.wall.get()); } else { self.b.peek().set(x, 6, z, Blocks::AIR); }
                    } else { self.b.peek().set(x, 5, z, Blocks::AIR).set(x, 6, z, Blocks::AIR); }
                }
            }
            for z in (-2..=2).step_by(4) {
                self.b.peek().set(-2, 3, z, Blueprint::sh(self.wall.get(), Blocks::S_STAIR_TOP + 0)).set(2, 3, z, Blueprint::sh(self.wall.get(),
                    Blocks::S_STAIR_TOP + 1));
            }
            for x in -2..=2 {
                self.b.peek().set(x, 3, 1, Props::at(Props::BARS, 3));
                for y in 0..3 { self.p.peek().bars.add(arr![x, y, 1, Props::at(Props::BARS, 3)]); }
            }
            self.b.peek().set(-2, 2, -1, Props::at(Props::WALL_LAMP, 1)).set(2, 2, -1, Props::at(Props::WALL_LAMP, 0));
            for x in arr![-2, 2].iter() {
                for y in 2..4 { self.b.peek().set(x, y, 0, Props::at(Props::CHAIN, 3)); }
            }
            self.p.peek().x0.set(-7);
            self.p.peek().x1.set(7);
            self.p.peek().z0.set(-3);
            self.p.peek().z1.set(3);
        } else if level == 1 {
            let stone: bool = self.s == Houses::st().HILL || self.s == Houses::st().DESERT || self.s == Houses::st().BLOSSOM;
            let leg: i32 = if stone { self.wall.get() } else if self.post.get() < 80 || self.post.get() > 89 { Blocks::LOG_OAK } else { self.post.get() };
            self.b.peek().fill(-5, -1, -1, 5, -1, 1, self.base.get());
            for m in arr![-1, 1].iter() {
                for y in 0..5 {
                    for x in 3..=5 {
                        for z in -1..=1 {
                            self.b.peek().set(m * x, y, z, if stone { if y == 0 { self.base.get() } else { self.wall.get() } } else if x == 4 && z == 0
                                || y == 0 { if y == 0 { self.base.get() } else { Blocks::P_OAK } } else if x == 4 { Blocks::P_OAK } else if z == 0 { Blocks::P_OAK } else { leg });
                        }
                    }
                }
            }
            for x in -2..=2 {
                for z in -1..=1 {
                    for y in 0..4 { self.b.peek().set(x, y, z, Blocks::AIR); }
                    self.b.peek().set(x, 4, z, self.floor.get());
                }
            }
            for x in -5_i32..=5 {
                for z in -1_i32..=1 {
                    let rim: bool = x.abs() == 5 || z != 0;
                    self.b.peek().set(x, 5, z, if rim { Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE) } else { Blocks::AIR }).set(x, 6, z, Blocks::AIR);
                    if z != 0 && x.abs() < 3 { self.b.peek().set(x, 3, z, Blueprint::sh(leg, Blocks::S_SLAB_TOP)); }
                }
            }
            for x in arr![-5, 5].iter() {
                for z in arr![-1, 1].iter() {
                    self.b.peek().set(x, 5, z, Blueprint::sh(if stone { Blocks::LOG_OAK } else { leg }, Blocks::S_PILLAR)).set(x, 6, z,
                        Blueprint::sh(if stone { Blocks::LOG_OAK } else { leg }, Blocks::S_PILLAR));
                }
            }
            self.gable(-5, 5, -1, 1, 7, true, 0);
            for x in -4..=4 { self.b.peek().set(x, 7, 0, Blocks::AIR); }
            self.b.peek().set(4, 5, 0, Blocks::LADDER | 1_i32 << 8);
            for m in arr![-1, 1].iter() {
                self.b.peek().set(m * 4, 2, 2, Props::at_3(Props::BANNER, 3, self.dye_a.get())).set(m * 3, 3, 2, Props::at(Props::WALL_LAMP, 3)).set(m * 3, 2,
                    -2, Props::at(Props::WALL_LAMP, 2));
            }
            for y in 0..5 { self.b.peek().set(4, y, -2, Blocks::LADDER | 2_i32 << 8); }
            self.b.peek().set(4, 5, -1, Blocks::AIR).set(4, 5, 0, Blocks::AIR);
            for x in -2..=2 {
                for y in 0..3 { self.p.peek().bars.add(arr![x, y, 0, Blueprint::sh(Blocks::P_OAK, Blocks::S_PANEL_X)]); }
            }
            self.p.peek().x0.set(-5);
            self.p.peek().x1.set(5);
            self.p.peek().z0.set(-2);
            self.p.peek().z1.set(2);
        } else {
            let leg: i32 = if self.s == Houses::st().HILL || self.s == Houses::st().DESERT
                || self.s == Houses::st().BLOSSOM { self.wall.get() } else { Blocks::LOG_OAK };
            for m in arr![-1, 1].iter() {
                self.b.peek().set(3 * m, -1, 0, self.base.get()).set(2 * m, -1, 0, self.base.get());
                for y in 0..3 { self.b.peek().set(2 * m, y, 0, leg); }
                self.b.peek().set(3 * m, 0, 0, if leg == Blocks::LOG_OAK { Blueprint::sh(leg, Blocks::S_FENCE) } else { leg }).set(2 * m, 1, 1,
                    Props::at(Props::WALL_LAMP, 3));
            }
            for x in -3..=3 {
                self.b.peek().set(x, 3, 0, Blueprint::sh(if self.s == Houses::st().BLOSSOM { Blocks::ROOF_TEAL } else { self.trim.get() }, Blocks::S_SLAB));
            }
            for x in -1..=1 {
                self.b.peek().set(x, -1, 0, self.base.get());
                for y in 0..3 { self.b.peek().set(x, y, 0, Blocks::AIR); }
                self.p.peek().bars.add(arr![x, 0, 0, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)]);
            }
            self.p.peek().x0.set(-3);
            self.p.peek().x1.set(3);
            self.p.peek().z0.set(self.p.peek().z1.put(0));
        }
        self.p.get()
    }
    pub fn crown(&self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        for x in x0..=x1 {
            for z in z0..=z1 {
                let e: bool = x == x0 || x == x1 || z == z0 || z == z1;
                self.b.peek().set(x, y, z, if e { self.wall.get() } else { Blocks::AIR });
                self.b.peek().set(x, y + 1, z, if e && x + z & 1 == 0 { self.wall.get() } else { Blocks::AIR });
            }
        }
    }
    /// A tower at a corner of the wall, with the door towards -z; h is the height of the walkway.
    pub fn turret(&self, level: i32, h: i32) -> Ref<Plan> {
        self.begin(Job::GUARD, &s!("Watchtower"));
        self.masonry();
        if level == 2 {
            self.disc(2, 0, -1, self.base.get(), self.base.get());
            self.drum(2, 0, 0, h + 3, self.wall.get(), self.base.get());
            self.disc(2, 0, h - 1, self.wall.get(), self.floor.get());
            self.disc(2, 0, h + 3, self.wall.get(), self.floor.get());
            Blueprint::door(self.b.peek(), 0, 0, -2, 2);
            for y in 0..=h + 3 { self.b.peek().set(-1, y, 1, Blocks::LADDER | 2_i32 << 8); }
            for q in arr![arr![-2, 0], arr![2, 0], arr![0, -2]].iter() { self.b.peek().set(q[0], h, q[1], Blocks::AIR).set(q[0], h + 1, q[1], Blocks::AIR); }
            self.pane(0, h + 1, 2, true);
            for y in (2..h - 1).step_by(3) { self.pane(0, y, 2, true); }
            self.b.peek().set(1, 1, 1, Blocks::AIR).set(1, h, 1, Blocks::LANTERN).set(1, 0, 1, Props::at(Props::BARREL, 0));
            if self.r.next_boolean() { self.cone(0, 0, 2., h + 4, 0.8, self.roof.get(), Props::at_3(Props::PENNANT, 1, self.dye_a.get())); } else {
                for z in -2..=2 {
                    for x in -2..=2 {
                        if Houses::in_(x, z, 2) && (!Houses::in_(x - 1, z, 2) || !Houses::in_(x + 1, z, 2) || !Houses::in_(x, z - 1, 2) || !Houses::in_(x, z
                            + 1, 2)) {
                            self.b.peek().set(x, h + 4, z, if x + z & 1 == 0 { self.wall.get() } else { Blueprint::sh(self.wall.get(), Blocks::S_SLAB) });
                        }
                    }
                }
                self.b.peek().set(0, h + 4, 0, Props::at_3(Props::PENNANT, 1, self.dye_b.get()));
            }
        } else {
            let mut leg: i32 = Blocks::LOG_OAK;
            let y1: i32 = h + 1;
            if self.post.get() >= 80 && self.post.get() <= 89 { leg = self.post.get(); }
            for x in arr![-1, 1].iter() {
                for z in arr![-1, 1].iter() {
                    self.b.peek().set(x, -1, z, self.base.get());
                    for y in 0..y1 + 3 { self.b.peek().set(x, y, z, Blueprint::sh(leg, Blocks::S_PILLAR)); }
                }
            }
            for x in -1..=1 {
                for z in -1..=1 {
                    self.b.peek().set(x, y1, z, self.floor.get());
                    if x != 0 && z != 0 { continue; }
                    for y in 0..y1 { self.b.peek().set(x, y, z, Blocks::AIR); }
                    self.b.peek().set(x, y1 + 1, z, if x == 0 && z == 0 { Blocks::AIR } else { Blueprint::sh(leg, Blocks::S_FENCE) }).set(x, y1 + 2, z,
                        Blocks::AIR);
                }
            }
            for y in 0..=y1 { self.b.peek().set(0, y, 0, Blocks::LADDER | 3_i32 << 8); }
            for y in 0..=y1 {
                self.b.peek().set(0, y, 1, Blueprint::sh(leg, if y % 2 == 0 { Blocks::S_SLAB_TOP } else { Blocks::S_SLAB }));
            }
            self.hip(-1, 1, -1, 1, y1 + 3, 1, 99);
            self.b.peek().set(0, y1 + 1, 0, Blocks::AIR);
            self.b.peek().set(1, y1, -2, Props::at(Props::WALL_LAMP, 2));
        }
        self.p.peek().x0.set(self.p.peek().z0.put(-3));
        self.p.peek().x1.set(self.p.peek().z1.put(3));
        self.p.get()
    }
    /// Where the guards sleep: rows of beds, weapon racks and a yard with straw men to fight.
    pub fn barracks(&self, n: i32) -> Ref<Plan> {
        self.begin(Job::GUARD, &s!("Barracks"));
        let half: i32 = n / 2;
        let d: i32 = 9;
        let w: i32 = max(9, half * 4 + 1);
        let x1: i32 = w / 2;
        self.shell(w, d, 1, if self.s == Houses::st().DESERT { Roof::FLAT } else { Roof::GABLE });
        for i in 0_i32..n {
            let mut x: i32 = -x1 + 1 + i % half * 4;
            let z: i32 = if i < half { -d + 1 } else { -3 };
            if x.abs() < 1 && z == -3 { x += 1; }
            self.b.peek().set(x, 0, z, Blocks::BED).set(x + 1, 0, z, Blocks::AIR).set(x + 1, 1, z, Blocks::AIR);
            self.p.peek().beds.add(arr![x + 1, 0, z, 1]);
            self.p.peek().folk.add(Job::GUARD);
            if x + 2 < x1 && self.b.peek().get(x + 2, 0, z) == Blocks::AIR && z != -3 {
                self.b.peek().set(x + 2, 0, z, if self.r.next_boolean() { Blocks::CHEST } else { Props::at(Props::RACK, 3) });
            }
        }
        self.b.peek().set(0, 0, -5, Props::at(Props::TABLE, 3)).set(0, 1, -5, Blocks::LANTERN).set(-1, 0, -5, Props::at_3(Props::CHAIR, 1,
            self.dye_a.get())).set(1, 0, -5, Props::at_3(Props::CHAIR, 0, self.dye_a.get()));
        self.front(Job::GUARD, x1);
        self.b.peek().set(x1, 1, 0, Props::at_3(Props::BANNER, 3, self.dye_a.get())).set(-x1, 1, 0, Props::at_3(Props::BANNER, 3, self.dye_a.get()));
        for z in (-6..=-2).step_by(2) {
            self.b.peek().set(x1 + 1, 0, z, Props::at_3(if z == -4 { Props::RACK } else { Props::DUMMY }, 1, 11));
        }
        self.done(x1 + 1, d + 1)
    }
    // ------------------------------------------------------------ main halls
    /// The seat of the village: elder, scribe and guards live here. Every region has its own kind.
    pub fn hall(&self) -> Ref<Plan> {
        self.begin(Job::ELDER, &s!("Main Hall"));
        let w: i32 = 15;
        let d: i32 = 17;
        let x1: i32 = 7;
        let h: i32 = 5;
        let f: Roof = self.s.hall;
        if f == Roof::GABLE && self.roof.get() == Blocks::THATCH && self.s == Houses::st().VALE { self.roof.set(Blocks::ROOF_RED); }
        if self.s == Houses::st().STEPPE {
            self.wall.set(Blocks::TIMBER);
            self.roof.set(Blocks::WOOL_RED);
        }
        let x0: i32 = -x1;
        let z0: i32 = -d;
        let z1: i32 = -1;
        self.b.peek().fill(x0, -1, z0, x1, -1, z1, self.base.get());
        self.b.peek().fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, if self.base.get() == Blocks::MARBLE { Blocks::MARBLE } else { self.floor.get() });
        Blueprint::walls(self.b.peek(), x0, x1, z0, z1, 0, h - 1, self.post.get(), self.base.get(), self.wall.get());
        for z in (z0 + 4..z1).step_by(4) {
            for x in arr![x0, x1].iter() {
                for y in 0..h { self.b.peek().set(x, y, z, self.post.get()); }
            }
        }
        for x in arr![-3, 3].iter() {
            for y in 0..h { self.b.peek().set(x, y, z1, self.post.get()).set(x, y, z0, self.post.get()); }
        }
        for z in (z0 + 2..z1 - 1).step_by(4) {
            for x in arr![x0, x1].iter() {
                self.pane(x, 2, z, false);
                self.pane(x, 3, z, false);
            }
        }
        for x in arr![-5, 5].iter() {
            self.pane(x, 2, z1, true);
            self.pane(x, 3, z1, true);
            self.pane(x, 2, z0, true);
        }
        match f {
            Roof::GABLE => {
                self.gable(x0, x1, z0, z1, h, false, self.wall.get());
                for x in arr![-1, 0, 1].iter() {
                    let x: i32 = x;
                    {
                        let mut y: i32 = h + 1;
                        while y < h + 4 - x.abs() {
                            self.pane(x, y, z1, true);
                            y += 1;
                        }
                    }
                }
                for z in (z0 + 4..z1).step_by(4) {
                    for x in x0 + 1..x1 { self.b.peek().set(x, h, z, Blueprint::sh(self.post.get(), Blocks::S_SLAB_TOP)); }
                }
            }
            Roof::PAGODA => {
                self.eaves(x0, x1, z0, z1, h);
                self.hip(x0, x1, z0, z1, h, 1, 3);
                let a: i32 = x0 + 3;
                let c: i32 = z0 + 3;
                let g: i32 = z1 - 3;
                for y in h + 2..h + 5 {
                    for z in c..=g {
                        {
                            let mut x: i32 = a;
                            while x <= -a {
                                let ex: bool = x == a || x == -a;
                                let ez: bool = z == c || z == g;
                                self.b.peek().set(x, y, z, if ex && ez { self.post.get() } else if ex || ez {
                                    if y == h + 3 && x + z & 1 == 0 { Blueprint::sh(Blocks::GLASS,
                                        if ex { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else { self.wall.get() }
                                } else { Blocks::AIR });
                                x += 1;
                            }
                        }
                    }
                }
                self.eaves(a, -a, c, g, h + 5);
                self.hip(a, -a, c, g, h + 5, 1, 99);
            }
            Roof::HIP => {
                self.flat(x0, x1, z0, z1, h);
                for cx in arr![x0, x1].iter() {
                    for cz in arr![z0, z1].iter() {
                        for y in -1..h + 4 {
                            for z in -1..=1 {
                                for x in -1..=1 {
                                    self.b.peek().set(cx + x, y, cz + z, if x == 0 && z == 0 && y > h { Blocks::AIR } else { Blocks::BR_STONE });
                                }
                            }
                        }
                        self.hip(cx - 1, cx + 1, cz - 1, cz + 1, h + 4, 1, 99);
                        self.pane(cx, h + 2, cz + (if cz == z1 { 1 } else { -1 }), true);
                    }
                }
                let a: i32 = -4;
                let c: i32 = -13;
                let g: i32 = -5;
                for y in h + 1..h + 4 {
                    for z in c..=g {
                        {
                            let mut x: i32 = a;
                            while x <= -a {
                                let ex: bool = x == a || x == -a;
                                let ez: bool = z == c || z == g;
                                self.b.peek().set(x, y, z, if ex || ez {
                                    if y == h + 2 && (x + z) % 2 == 0 && !(ex && ez) { Blueprint::sh(Blocks::GLASS,
                                        if ex { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X }) } else { Blocks::BR_STONE }
                                } else { Blocks::AIR });
                                x += 1;
                            }
                        }
                    }
                }
                self.hip(a, -a, c, g, h + 4, 1, 99);
                self.b.peek().fill(a + 1, h, c + 1, -a - 1, h, g - 1, Blocks::AIR);
            }
            _ => {
                self.flat(x0, x1, z0, z1, h);
                let cz: i32 = (z0 + z1) / 2;
                self.disc(6, cz, h, Blocks::BR_SAND, Blocks::AIR);
                self.drum(6, cz, h + 1, h + 2, self.wall.get(), 0);
                for a in arr![arr![-6, 0], arr![6, 0], arr![0, -6], arr![0, 6]].iter() { self.pane(a[0], h + 1, cz + a[1], a[0] == 0); }
                self.dome(0, cz, 6, h + 3, Blocks::ROOF_TEAL);
                for cx in arr![x0, x1].iter() {
                    for z in arr![z0, z1].iter() {
                        for y in 0..h + 3 { self.b.peek().set(cx, y, z, self.post.get()); }
                        self.dome(cx, z, 1, h + 3, Blocks::ROOF_TEAL);
                    }
                }
            }
        }
        // porch, banners and lamps
        self.b.peek().fill(-3, 0, 0, 3, h - 1, 3, Blocks::AIR);
        self.b.peek().fill(-3, -1, 0, 3, -1, 3, self.base.get());
        for x in arr![-3, 3].iter() {
            for y in 0..4 {
                self.b.peek().set(x, y, 3, Blueprint::sh(if self.base.get() == Blocks::MARBLE
                    || self.s == Houses::st().DESERT { Blocks::MARBLE } else { self.post.get() }, Blocks::S_PILLAR));
            }
        }
        for x in -4_i32..=4 {
            for z in 0_i32..=4 {
                self.b.peek().set(x, 4, z, Blueprint::sh(if z == 4 || x.abs() == 4 { self.roof.get() } else { self.floor.get() }, Blocks::S_SLAB));
            }
        }
        Blueprint::door(self.b.peek(), 0, 0, z1, 3);
        for x in arr![-1, 1].iter() {
            self.b.peek().set(x, 1, z1, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X)).set(x, 0, z1, self.post.get());
        }
        for x in arr![-5, 5].iter() { self.b.peek().set(x, 1, 0, Props::at_3(Props::BANNER, 3, self.dye_a.get())); }
        for x in arr![-2, 2].iter() { self.b.peek().set(x, 0, 3, Props::at(Props::BRAZIER, 3)); }
        // inside: a red carpet to the high seat, long tables, a map table, and chambers at the back
        for z in (z0 + 3..=-2).rev() { self.b.peek().set(0, 0, z, Props::at_3(Props::RUG, 3, self.dye_a.get())); }
        self.b.peek().set(0, 0, z0 + 1, Props::at_3(Props::THRONE, 3, self.dye_a.get()));
        self.p.peek().work.set(arr![0, 0, z0 + 2, 3]);
        for x in arr![-2, 2].iter() {
            self.b.peek().set(x, 0, z0 + 1, Props::at(Props::BRAZIER, 3)).set(x, 2, z0 + 1, Props::at_3(Props::BANNER, 3,
                if x < 0 { self.dye_a.get() } else { self.dye_b.get() }));
        }
        for x in arr![-4, 4].iter() {
            for z in -9..=-4 {
                self.b.peek().set(x, 0, z, Props::at(Props::TABLE, 3));
                self.b.peek().set(x - 1, 0, z, Props::at_3(Props::CHAIR, 1, self.dye_a.get())).set(x + 1, 0, z, Props::at_3(Props::CHAIR, 0, self.dye_a.get()));
                if z % 2 == 0 { self.b.peek().set(x, 1, z, if z == -6 { Props::at(Props::CANDLES, 3) } else { Blocks::LANTERN }); }
            }
        }
        self.b.peek().set(-6, 0, -2, Props::at_3(Props::LECTERN, 3, self.dye_b.get())).set(6, 0, -2, Props::at(Props::MAPTABLE, 3)).set(-6, 2, -8,
            Props::at_3(Props::BANNER, 1, self.dye_b.get())).set(6, 2, -8, Props::at_3(Props::BANNER, 0, self.dye_b.get()));
        let q: i32 = z0 + 5;
        for x in 3..=6 {
            for y in 0..3 {
                if x != 4 || y > 1 {
                    self.b.peek().set(x, y, q, if y == 2 { Blueprint::sh(self.post.get(), Blocks::S_CUBE) } else { self.wall.get() }).set(-x, y, q,
                        if y == 2 { self.post.get() } else { self.wall.get() });
                }
            }
        }
        for z in z0 + 1..q {
            for y in 0..3 { self.b.peek().set(3, y, z, self.wall.get()).set(-3, y, z, self.wall.get()); }
        }
        for x in arr![-6, 6].iter() {
            self.b.peek().set(x, 0, z0 + 1, Blocks::BED).set(x, 0, z0 + 3, Blocks::BED);
            let o: i32 = if x < 0 { 1 } else { -1 };
            self.p.peek().beds.add(arr![x + o, 0, z0 + 1, if x < 0 { 1 } else { 0 }]);
            self.p.peek().beds.add(arr![x + o, 0, z0 + 3, if x < 0 { 1 } else { 0 }]);
            self.b.peek().set(x + 2 * o, 0, z0 + 1, if x < 0 { Blocks::SHELF } else { Blocks::CHEST }).set(x + 2 * o, 1, z0 + 1, Blocks::LANTERN);
        }
        self.p.peek().folk.add_all(&List::of([Job::ELDER, Job::SCRIBE, Job::GUARD, Job::GUARD]));
        self.p.peek().z1.set(4);
        self.done(9, 18)
    }
    /// Where the ruler of a big town lives: two tall floors between two towers, a terrace on pillars, a great room with a stair, chambers, a library and a
    /// study.
    pub fn manor(&self) -> Ref<Plan> {
        self.begin(Job::RULER, &s!("Manor"));
        if self.roof.get() == Blocks::THATCH {
            self.roof.set(if self.s == Houses::st().PINE { Blocks::ROOF_BLUE } else if self.s == Houses::st().FEN
                || self.s == Houses::st().GROVE { Blocks::ROOF_TEAL } else if self.s == Houses::st().STEPPE { Blocks::WOOL_RED } else { Blocks::ROOF_RED });
        }
        if self.wall.get() == Blocks::WOOL || self.wall.get() == Blocks::LOG_PINE { self.wall.set(if self.s == Houses::st().PINE { Blocks::P_PINE } else { Blocks::PLASTER }); }
        self.base.set(if self.s == Houses::st().DESERT { Blocks::BR_SAND } else if self.s == Houses::st().PINE
            || self.s == Houses::st().STEPPE { Blocks::BR_STONE } else if self.s == Houses::st().HILL { Blocks::BR_SLATE } else { Blocks::MARBLE });
        let f: Roof = if self.s == Houses::st().DESERT { Roof::FLAT } else if self.s == Houses::st().BLOSSOM
            || self.s == Houses::st().GROVE { Roof::PAGODA } else if self.s == Houses::st().HILL { Roof::HIP } else { Roof::GABLE };
        let x1: i32 = 8;
        let z0: i32 = -13;
        let fz: i32 = if f == Roof::FLAT { -1 } else { 0 };
        self.shell(17, 13, 2, f);
        // two towers at the front corners, with a lamp behind their slits
        let t: i32 = if self.s == Houses::st().DESERT { Blocks::BR_SAND } else if self.s == Houses::st().PINE
            || self.s == Houses::st().FEN { Blocks::COBBLE } else { Blocks::BR_STONE };
        for c in arr![-x1, x1].iter() {
            for y in -1..9 {
                for z in -2..=0 {
                    for x in c - 1..=c + 1 { self.b.peek().set(x, y, z, if y == 3 || y == 8 { self.base.get() } else { t }); }
                }
            }
            for y in arr![1, 5].iter() {
                self.b.peek().set(c, y, -1, Blocks::LANTERN);
                self.pane(c, y, 0, true);
                self.b.peek().set(c + (if c < 0 { -1 } else { 1 }), y, -1, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
            }
            if f == Roof::FLAT {
                self.b.peek().fill(c - 1, 9, -2, c + 1, 9, 0, self.base.get());
                self.dome(c, -1, 1, 10, Blocks::ROOF_TEAL);
            } else { self.hip(c - 1, c + 1, -2, 0, 9, 1, 99); }
        }
        // the terrace on pillars, with a door from the floor above
        self.b.peek().fill(-3, -1, 0, 3, -1, 3, self.base.get());
        for x in arr![-3, 3].iter() {
            for y in 0..3 {
                self.b.peek().set(x, y, 3, Blueprint::sh(if self.base.get() == Blocks::BR_SLATE { Blocks::BR_STONE } else { self.base.get() },
                    Blocks::S_PILLAR));
            }
        }
        for z in fz + 1..=3 {
            for x in -3_i32..=3 {
                let e: bool = z == 3 || x.abs() == 3;
                self.b.peek().set(x, 3, z, Blueprint::sh(if e { self.base.get() } else { self.floor.get() }, Blocks::S_SLAB_TOP));
                self.b.peek().set(x, 4, z, if e { Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE) } else { Blocks::AIR });
            }
        }
        for x in arr![-3, 3].iter() { self.b.peek().set(x, 5, 3, Blocks::LANTERN); }
        Blueprint::door(self.b.peek(), 0, 4, fz, 3);
        for x in arr![-2, 2].iter() { self.b.peek().set(x, 4, 2, Props::at_3(Props::SHRUB, 3, self.dye())); }
        // hedges, flowers and banners along the front
        for o in arr![-1, 1].iter() {
            for x in 4..=8 {
                for z in 1..=3 { self.b.peek().set(o * x, -1, z, Blocks::GRASS); }
            }
            let leaf: i32 = if self.s == Houses::st().BLOSSOM { Blocks::L_CHERRY } else if self.s == Houses::st().PINE { Blocks::L_PINE } else { Blocks::L_OAK };
            if self.s != Houses::st().DESERT {
                for x in 4..=8 { self.b.peek().set(o * x, 0, 3, leaf); }
            }
            for x in 4..=7 {
                self.b.peek().set(o * x, 0, 1, arr![Blocks::FL_RED, Blocks::FL_WHITE, Blocks::FL_YELLOW, Blocks::FL_BLUE][x + (if o > 0 { 1 } else { 0 }) & 3]);
            }
            self.b.peek().set(o * 5, 1, 0, Props::at_3(Props::BANNER, 3, if o < 0 { self.dye_a.get() } else { self.dye_b.get() }));
            self.b.peek().set(o * 3, 0, 1, Props::at(Props::BRAZIER, 3));
            self.p.peek().posts.add(arr![o * 2, 0, 3, 3]);
        }
        // the great room: a carpet to the high seat between two walls of chambers
        self.b.peek().fill(-2, -1, z0 + 1, 2, -1, -2, if self.base.get() == Blocks::BR_SLATE { Blocks::BR_STONE } else { self.base.get() });
        for z in (z0 + 3..=-2).rev() { self.b.peek().set(0, 0, z, Props::at_3(Props::RUG, 3, self.dye_a.get())); }
        self.b.peek().set(0, 0, z0 + 1, Props::at_3(Props::THRONE, 3, self.dye_a.get()));
        self.p.peek().work.set(arr![0, 0, z0 + 2, 3]);
        for x in arr![-2, 2].iter() {
            self.b.peek().set(x, 0, z0 + 1, Props::at(Props::BRAZIER, 3)).set(x, 2, z0 + 1, Props::at_3(Props::BANNER, 3,
                if x < 0 { self.dye_a.get() } else { self.dye_b.get() }));
        }
        for o in arr![-1, 1].iter() {
            for y in 0..3 {
                for z in z0 + 1..=-8 { self.b.peek().set(o * 3, y, z, if z == -8 { self.post.get() } else { self.wall.get() }); }
                for x in 4..=7 {
                    if x != 5 || y > 1 { self.b.peek().set(o * x, y, -8, if y == 2 { self.post.get() } else { self.wall.get() }); }
                }
            }
            self.b.peek().set(o * 2, 1, -8, Blocks::AIR);
        }
        for o in arr![-1, 1].iter() {
            self.b.peek().set(o * 7, 0, -12, Blocks::BED).set(o * 7, 0, -10, Blocks::BED);
            self.p.peek().beds.add(arr![o * 6, 0, -12, if o < 0 { 1 } else { 0 }]);
            self.p.peek().beds.add(arr![o * 6, 0, -10, if o < 0 { 1 } else { 0 }]);
            self.b.peek().set(o * 4, 0, -12, if o < 0 { Blocks::SHELF } else { Blocks::CHEST }).set(o * 4, 1, -12, Blocks::LANTERN);
            if o < 0 { self.b.peek().set(-5, 0, -12, Blocks::CHEST); } else { self.b.peek().set(4, 0, -10, Props::at(Props::RACK, 1)); }
        }
        self.p.peek().folk.add_all(&List::of([Job::RULER, Job::VILLAGER, Job::GUARD, Job::GUARD]));
        // a long table on one side, a stair and books on the other
        for z in -6..=-3 {
            self.b.peek().set(5, 0, z, Props::at(Props::TABLE, 3)).set(4, 0, z, Props::at_3(Props::CHAIR, 1, self.dye_a.get())).set(6, 0, z,
                Props::at_3(Props::CHAIR, 0, self.dye_a.get()));
            self.b.peek().set(5, 1, z, if z == -3 { Props::at_3(Props::VASES, 3, self.dye_b.get()) } else if z == -5 { Props::at(Props::CANDLES,
                3) } else if z == -6 { Blocks::LANTERN } else { Props::at(Props::BREAD, 3) });
        }
        for k in 0..4 {
            self.b.peek().set(-7, k, -3 - k, Blueprint::sh(self.floor.get(), Blocks::S_STAIR + 3));
            for y in 0..k { self.b.peek().set(-7, y, -3 - k, self.floor.get()); }
            if k == 1 || k == 2 { self.b.peek().set(-7, 3, -3 - k, Blocks::AIR); }
            if k < 3 { self.b.peek().set(-6, 4, -3 - k, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)); }
        }
        self.b.peek().set(-7, 4, -2, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE));
        self.b.peek().set(-6, 0, -7, Blocks::SHELF).set(-6, 1, -7, Blocks::SHELF).set(-4, 0, -7, Blocks::SHELF).set(-4, 1, -7, Blocks::LANTERN).set(-4, 0, -3,
            Props::at(Props::MAPTABLE, 3));
        // upstairs: a study, a harp and what the town has saved
        for x in -2..=2 {
            for z in -7..=-5 { self.b.peek().set(x, 4, z, Props::at_3(Props::RUG, 3, self.dye_b.get())); }
        }
        self.b.peek().set(0, 4, -12, Blocks::SHELF).set(0, 5, -12, Blocks::SHELF).set(-2, 4, -12, Blocks::SHELF).set(-2, 5, -12, Blocks::LANTERN).set(2, 4,
            -12, Blocks::SHELF).set(2, 5, -12, Blocks::SHELF).set(0, 4, -9, Props::at(Props::TABLE, 3)).set(0, 5, -9, Props::at(Props::CANDLES, 3)).set(0, 4,
            -10, Props::at_3(Props::CHAIR, 3, self.dye_a.get())).set(6, 4, -12, Blocks::CHEST).set(4, 4, -12, Blocks::CHEST).set(7, 4, -9,
            Props::at(Props::HARP, 0)).set(-7, 4, -12, Props::at_3(Props::VASES, 1, self.dye_a.get())).set(-6, 4, -10, Props::at_3(Props::LECTERN, 1,
            self.dye_b.get())).set(6, 4, -4, Props::at(Props::TABLE, 0)).set(6, 5, -4, Blocks::LANTERN).set(5, 4, -4, Props::at_3(Props::CHAIR, 1,
            self.dye_b.get())).set(4, 4, -2, Props::at_3(Props::SHRUB, 3, self.dye()));
        self.p.peek().z1.set(4);
        self.done(10, 14)
    }
    // ------------------------------------------------------------ the middle of the village
    /// What stands on the village square: a well, a fountain, the founder's statue, a bell or a garden.
    pub fn centre(&self, kind: i32) -> Ref<Plan> {
        self.begin(Job::VILLAGER, &s!("Square"));
        let q: i32 = 5;
        for z in -q..=q {
            for x in -q..=q {
                if Houses::in_(x, z, q) {
                    self.b.peek().set(x, -1, z, if x * x + z * z > 17 && x * x + z * z < 24 { if self.base.get() == Blocks::COBBLE { Blocks::BR_STONE } else { Blocks::COBBLE } } else { self.base.get() });
                    for y in 0..4 { self.b.peek().set(x, y, z, Blocks::AIR); }
                }
            }
        }
        match kind {
            0 => {
                self.b.peek().fill(-1, 0, -1, 1, 0, 1, Blocks::BR_STONE);
                self.b.peek().set(0, 0, 0, Blocks::WATER).set(0, -1, 0, Blocks::WATER).set(0, -2, 0, Blocks::BR_STONE);
                for x in arr![-1, 1].iter() {
                    for y in 1..3 { self.b.peek().set(x, y, 0, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE)); }
                }
                self.hip(-1, 1, -1, 1, 3, 0, 9);
                self.b.peek().set(0, 3, 0, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_SLAB_TOP));
                for y in 1..3 { self.b.peek().set(0, y, 0, Props::at(Props::CHAIN, 3)); }
            }
            1 => {
                for z in -3..=3 {
                    for x in -3..=3 {
                        if Houses::in_(x, z, 3) {
                            let e: bool = !Houses::in_(x - 1, z, 3) || !Houses::in_(x + 1, z, 3) || !Houses::in_(x, z - 1, 3) || !Houses::in_(x, z + 1, 3);
                            self.b.peek().set(x, 0, z, if e { Blueprint::sh(Blocks::MARBLE, Blocks::S_SLAB) } else { Blocks::WATER }).set(x, -1, z,
                                Blocks::MARBLE);
                        }
                    }
                }
                self.b.peek().set(0, 0, 0, Blocks::MARBLE).set(0, 1, 0, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)).set(0, 2, 0, Blocks::MARBLE).set(0, 3,
                    0, Blocks::CRYSTAL_CYAN | Blocks::PLACED);
            }
            2 => {
                self.b.peek().set(0, 0, 0, Props::at_3(Props::STATUE, 3, self.dye_a.get()));
                for a in arr![arr![-3, 0, 1], arr![3, 0, 0], arr![0, -3, 2], arr![0, 3, 3]].iter() { self.b.peek().set(a[0], 0, a[1],
                    Props::at_3(Props::FLOWERBOX, a[2], self.dye_a.get())); }
            }
            3 => {
                self.b.peek().fill(-1, 0, -1, 1, 0, 1, Blueprint::sh(self.base.get(), Blocks::S_SLAB));
                self.b.peek().set(0, 0, 0, self.base.get()).set(0, 1, 0, Props::at(Props::BELL, 3));
                for x in arr![-1, 1].iter() { self.b.peek().set(x, 0, 0, self.base.get()); }
            }
            _ => {
                for a in arr![arr![-3, -3], arr![3, -3], arr![-3, 3], arr![3, 3]].iter() {
                    self.b.peek().set(a[0], 0, a[1], Blocks::MARBLE).set(a[0], 1, a[1], Props::at_3(Props::SHRUB, 3, self.dye()));
                }
                for x in -1..=1 {
                    for z in -1..=1 {
                        if x != 0 || z != 0 {
                            self.b.peek().set(x, 0, z, Props::at_3(Props::FLOWERBOX, if x == -1 { 0 } else if x == 1 { 1 } else if z < 0 { 2 } else { 3 },
                                self.dye()));
                        }
                    }
                }
                self.b.peek().set(0, 0, 0, Blocks::MARBLE).set(0, 1, 0, Props::at(Props::BRAZIER, 3));
            }
        }
        let mut k: i32 = 0;
        for a in arr![arr![-4, -2, 1], arr![4, 2, 0], arr![-2, 4, 2], arr![2, -4, 3]].iter() {
            self.b.peek().set(a[0], 0, a[1], if rt::num::inc(&mut k) % 2 == 0 { Props::at(Props::LAMPPOST, a[2]) } else { Props::at_3(Props::CHAIR, a[2] ^ 1,
                self.dye_a.get()) });
        }
        self.p.peek().x0.set(self.p.peek().z0.put(-q));
        self.p.peek().x1.set(self.p.peek().z1.put(q));
        self.p.get()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Roof(pub i16);
#[derive(Default)]
pub struct RoofData {}
rt::kinds!(Roof, RoofData, RoofStatics, "hp.Houses.Roof", ["GABLE", "HIP", "FLAT", "PAGODA", "CONE", "DOME"]);
/// What all of `Roof` share.
#[derive(Default)]
pub struct RoofStatics { pub all: rt::shared::Kinds<Roof, RoofData>, }
static ROOF_STATICS: rt::shared::Statics<RoofStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Roof {
    pub const GABLE: Roof = Roof(0);
    pub const HIP: Roof = Roof(1);
    pub const FLAT: Roof = Roof(2);
    pub const PAGODA: Roof = Roof(3);
    pub const CONE: Roof = Roof(4);
    pub const DOME: Roof = Roof(5);
    #[inline]
    pub fn st() -> &'static RoofStatics { ROOF_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static RoofStatics) { st.all.make(6, Roof); }
    pub fn construct(self) {}
}

/// What the people of a region build with. Lists are chosen from at random.
#[derive(Default)]
#[repr(C)]
pub struct Style {
    pub town: Str,
    pub posts: Arr<i32>,
    pub walls: Arr<i32>,
    pub bases: Arr<i32>,
    pub floors: Arr<i32>,
    pub roofs: Arr<i32>,
    pub shapes: Arr<Roof>,
    pub hall: Roof,
    pub round: f64,
}
impl rt::Obj for Style {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 266, name: "hp.Houses$Style", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.posts, to);
        rt::cycles::see(&self.walls, to);
        rt::cycles::see(&self.bases, to);
        rt::cycles::see(&self.floors, to);
        rt::cycles::see(&self.roofs, to);
        rt::cycles::see(&self.shapes, to);
        rt::cycles::see(&self.hall, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.town, &o.town) && rt::Key::same(&self.posts, &o.posts) && rt::Key::same(&self.walls, &o.walls) && rt::Key::same(&self.bases,
            &o.bases) && rt::Key::same(&self.floors, &o.floors) && rt::Key::same(&self.roofs, &o.roofs) && rt::Key::same(&self.shapes, &o.shapes)
            && rt::Key::same(&self.hall, &o.hall) && rt::Key::same(&self.round, &o.round))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0,
            rt::Key::hash(&self.town)), rt::Key::hash(&self.posts)), rt::Key::hash(&self.walls)), rt::Key::hash(&self.bases)), rt::Key::hash(&self.floors)),
            rt::Key::hash(&self.roofs)), rt::Key::hash(&self.shapes)), rt::Key::hash(&self.hall)), rt::Key::hash(&self.round)))
    }
}
#[allow(dead_code)]
impl Style {
    pub fn new(town: &Str, posts: &Arr<i32>, walls: &Arr<i32>, bases: &Arr<i32>, floors: &Arr<i32>, roofs: &Arr<i32>, shapes: &Arr<Roof>, hall: Roof,
        round: f64) -> Ref<Style> {
        Ref::new(Style {
            town: town.clone(), posts: posts.clone(), walls: walls.clone(), bases: bases.clone(), floors: floors.clone(), roofs: roofs.clone(),
                shapes: shapes.clone(), hall, round
        })
    }
}

/// A finished building: its blocks, who lives there, where the keeper works (x, y, z, side they face) and the beds.
#[derive(Default)]
#[repr(C)]
pub struct Plan {
    pub b: Var<Ref<Blueprint>>,
    pub job: Var<Job>,
    pub work: Var<Arr<i32>>,
    pub beds: Fin<List<Arr<i32>>>,
    pub folk: Fin<List<Job>>,
    /// Where the guards of the house stand: x, y, z, side.
    pub posts: Fin<List<Arr<i32>>>,
    /// Tops of chimneys.
    pub smoke: Fin<List<Arr<i32>>>,
    /// Cells that shut a gate: x, y, z, voxel.
    pub bars: Fin<List<Arr<i32>>>,
    pub x0: Var<i32>,
    pub x1: Var<i32>,
    pub z0: Var<i32>,
    pub z1: Var<i32>,
}
impl rt::Obj for Plan {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 267, name: "hp.Houses$Plan", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.job, to);
        rt::cycles::see(&self.work, to);
        rt::cycles::see(&self.beds, to);
        rt::cycles::see(&self.folk, to);
        rt::cycles::see(&self.posts, to);
        rt::cycles::see(&self.smoke, to);
        rt::cycles::see(&self.bars, to);
    }
}
#[allow(dead_code)]
impl Plan {
    pub fn new() -> Ref<Plan> {
        let it = Ref::<Plan>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.beds, List::new());
        Fin::init(&self.folk, List::new());
        Fin::init(&self.posts, List::new());
        Fin::init(&self.smoke, List::new());
        Fin::init(&self.bars, List::new());
        self.z1.set(1);
    }
    pub fn turned(&self, turns: i32) -> Ref<Plan> {
        let p: Ref<Plan> = Plan::new();
        p.b.set(self.b.peek().rotated(turns));
        p.job.set(self.job.get());
        p.folk.add_all(&self.folk);
        p.work.set(if self.work.peek().is_null() { Arr::NULL } else { Plan::turn(self.work.peek(), turns) });
        for q in self.beds.iter() { p.beds.add(Plan::turn(&q, turns)); }
        for q in self.posts.iter() { p.posts.add(Plan::turn(&q, turns)); }
        for q in self.smoke.iter() { p.smoke.add(Plan::turn(&q, turns)); }
        for q in self.bars.iter() {
            let w: Arr<i32> = Plan::turn(&arr![q[0], q[1], q[2], 0], turns);
            p.bars.add(arr![w[0], w[1], w[2], Blueprint::rot_v(q[3], turns)]);
        }
        let a: Arr<i32> = Plan::turn(&arr![self.x0.get(), 0, self.z0.get(), 0], turns);
        let c: Arr<i32> = Plan::turn(&arr![self.x1.get(), 0, self.z1.get(), 0], turns);
        p.x0.set(min(a[0], c[0]));
        p.x1.set(max(a[0], c[0]));
        p.z0.set(min(a[2], c[2]));
        p.z1.set(max(a[2], c[2]));
        p
    }
    pub fn turn(m: &Arr<i32>, turns: i32) -> Arr<i32> {
        let mut x: i32 = m[0];
        let mut z: i32 = m[2];
        let mut s: i32 = m[3];
        for t in 0..turns & 3 {
            let n: i32 = -z;
            z = x;
            x = n;
            s = Houses::st().SIDE[s];
        }
        arr![x, m[1], z, s]
    }
}

