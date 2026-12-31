#[allow(unused_imports)]
use crate::prelude::*;

/// Things put somewhere to be looked at: a sword above the fireplace, a helmet on the shelf, a pie on the table. Any item can be
/// placed on the floor, on walls, ceilings and furniture, turned, tipped and resized. What holds it must stay: when the block
/// behind it goes, it falls down as an item. P starts and ends placing, a right click takes something back.
#[derive(Default)]
#[repr(C)]
pub struct Decor {
    pub g: Fin<Ref<Game>>,
    pub all: Fin<List<Ref<Thing>>>,
    /// What the hero is about to put down, and whether it fits there.
    pub ghost: Var<Ref<Thing>>,
    pub fits: Var<bool>,
    pub on: Var<bool>,
    pub pose: Var<i32>,
    pub size: Var<i32>,
    pub next: Var<i32>,
    pub yaw: Var<f64>,
    pub last: Var<Ref<items::Stack>>,
    /// The thing under the crosshair.
    pub facing: Var<Ref<Thing>>,
}
impl rt::Obj for Decor {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 181, name: "hp.Decor", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.all, to);
        rt::cycles::see(&self.ghost, to);
        rt::cycles::see(&self.last, to);
        rt::cycles::see(&self.facing, to);
    }
}
/// What all of `Decor` share.
#[derive(Default)]
pub struct DecorStatics {
    pub POSES: Fin<Arr<Str>>,
    pub SIZES: Fin<Arr<f64>>,
}
static DECOR_STATICS: rt::shared::Statics<DecorStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Decor {
    /// How something is placed.
    pub const UPRIGHT: i32 = 0;
    pub const FLAT: i32 = 1;
    pub const OVER: i32 = 2;
    pub const MOST: i32 = 6000;
    #[inline]
    pub fn st() -> &'static DecorStatics { DECOR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DecorStatics) {
        Fin::init(&st.POSES, arr![s!("upright"), s!("flat"), s!("upside down")]);
        Fin::init(&st.SIZES, arr![0.5, 0.75, 1., 1.25, 1.5, 2., 2.5, 3.]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Decor> {
        let it = Ref::<Decor>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.all, List::new());
        self.size.set(2);
        Fin::init(&self.g, g.clone());
    }
    /// The front and the top of a thing in its own directions.
    pub fn axes(s: &Ref<items::Stack>) -> Arr<Arr<f64>> {
        if !s.tool.peek().is_null() { arr![arr![1., 0., 0.], arr![0., 0., -1.]] } else if !s.wear.peek().is_null()
            && s.wear.peek().slot.get() == wear::Slot::SHIELD { arr![arr![1., 0., 0.], arr![0., 0., 1.]] } else { arr![arr![0., 0., 1.], arr![0., 1., 0.]] }
    }
    /// How long its longest side is when nobody changes it: weapons, clothes and furniture as they are, blocks small, everything else as it lies in a hand.
    pub fn natural(s: &Ref<items::Stack>, l: &Ref<gear::Look>) -> f64 {
        if !s.tool.peek().is_null() || !s.wear.peek().is_null() || s.id.get() == Items::BOAT { l.size.get() as f64 } else if Blocks::block(s.id.get()) {
            if Blocks::st().KIND[s.id.get()] as i32 == Blocks::K_CUBE as i32 || Blocks::st().KIND[s.id.get()] as i32 == Blocks::K_SMOOTH as i32
                || Blocks::st().KIND[s.id.get()] as i32 == Blocks::K_TRUNK as i32 { 0.35 } else { min(1., l.size.get()) as f64 * 0.6 }
        } else if s.id.get() == Items::GLIDER { l.size.get() as f64 } else { 0.34 }
    }
    pub fn clear(&self) {
        self.all.clear();
        self.ghost.set(Ref::NULL);
        self.facing.set(Ref::NULL);
        self.on.set(false);
    }
    // ------------------------------------------------------------ putting down and taking
    pub fn toggle(&self) {
        let h: Ref<items::Stack> = self.g.player.peek().held();
        if !self.on.get() && h.is_null() {
            self.g.toast(&s!("Hold what you want to place"));
            return;
        }
        self.on.set(!self.on.get());
        self.ghost.set(Ref::NULL);
        self.last.set(Ref::NULL);
        self.g.sound.ui(&s!("open"), 0.5, if self.on.get() { 1.1 } else { 0.9 });
    }
    /// Input while something is being placed; true when the hands have nothing else to do.
    pub fn control(&self, active: bool) -> bool {
        if !self.on.get() { return false; }
        let w: Ref<Window> = self.g.win.clone();
        let h: Ref<items::Stack> = self.g.player.peek().held();
        if h.is_null() || self.g.player.peek().a.dead() || self.g.build.on.get() || !self.g.player.peek().boat.peek().is_null() {
            self.on.set(false);
            self.ghost.set(Ref::NULL);
            return false;
        }
        if h != self.last.get() {
            if self.last.peek().is_null() || self.last.peek().id.get() != h.id.get() || !h.tool.peek().is_null() || !h.wear.peek().is_null() {
                self.pose.set(if !h.tool.peek().is_null() || !h.wear.peek().is_null()
                    && h.wear.peek().slot.get() == wear::Slot::SHIELD { Decor::FLAT } else { Decor::UPRIGHT });
                self.yaw.set(0.);
                self.size.set(2);
            }
            self.last.set(h.clone());
        }
        if active {
            let wh: i32 = if Key::ZOOM.held(&w) { 0 } else { signum(Key::turn(&w)) as i32 };
            if wh != 0 {
                if Key::EXTRA.held(&w) { self.size.set(rt::names::max(0, min(Decor::st().SIZES.len() - 1, self.size.get()
                    + wh))); } else { self.yaw.set(Actor::wrap(self.yaw.get() + wh as f64 * PI / 12.)); }
                self.g.sound.ui(&s!("click"), 0.25, 1.2);
            }
            if Key::SHAPE.hit(&w) {
                self.pose.set((self.pose.get() + 1) % 3);
                self.g.sound.ui(&s!("click"), 0.4, 1.1);
            }
        }
        self.aim(&h);
        self.g.player.peek().prompt.set(if self.ghost.peek().is_null() { s!("Look at a floor, a wall or a table") } else {
            cat!("[Attack]: put it here   [Wheel]: turn   [Extra] + [wheel]: size ", (Decor::st().SIZES[self.size.get()] * 100.) as i32, "%   [Shape]: ",
                Decor::st().POSES[self.pose.get()].clone(), "   [Lineup]: line up   [Decor]: done")
        });
        if active && (Key::ATTACK.hit(&w) || Key::USE.hit(&w)) && !self.ghost.peek().is_null() {
            if !self.fits.get() { self.g.toast(&s!("There is no room for it here")); } else {
                let t: Ref<Thing> = self.ghost.get();
                self.ghost.set(Ref::NULL);
                t.s.set(h.copy(1));
                self.all.add(t.clone());
                if !self.g.creative.get() {
                    if h.n.dec() - 1 <= 0 { self.g.player.peek().bag.s.set(self.g.player.peek().slot.get(), Ref::NULL); }
                    self.g.player.peek().bag.changes.add(1);
                }
                self.g.sound.at(&s!("place"), t.x.get(), t.y.get(), t.z.get(), 0.7, 1.3);
                self.g.fx.burst(Fx::PUFF, 5, t.x.get(), t.y.get(), t.z.get(), 0.12, 0.5, 0.12, 0.35, 0x70e0d4c0, 0., 0.);
                self.g.goal(&s!("decor"));
                if h.n.get() <= 0 { self.on.set(false); }
            }
        }
        true
    }
    pub fn aim(&self, h: &Ref<items::Stack>) {
        self.ghost.set(Ref::NULL);
        let r: Ref<space::Ray> = self.g.player.peek().look.get();
        if r.is_null() || r.v.get() & 255 != 0 && Blocks::st().KIND[r.v.get() & 255] as i32 == Blocks::K_PLANT as i32 { return; }
        let t: Ref<Thing> = Thing::new();
        t.s.set(h.clone());
        t.pose.set(self.pose.get());
        t.size.set(self.size.get());
        let l: f64 = (r.n.peek()[0] * r.n.peek()[0] + r.n.peek()[1] * r.n.peek()[1] + r.n.peek()[2] * r.n.peek()[2]).sqrt();
        if l < 1e-6 { return; }
        t.nx.set(r.n.peek()[0] / l);
        t.ny.set(r.n.peek()[1] / l);
        t.nz.set(r.n.peek()[2] / l);
        if t.ny.get().abs() < 0.5 {
            let k: f64 = hypot(t.nx.get(), t.nz.get());
            t.nx.div(k);
            t.nz.div(k);
            t.ny.set(0.);
        }
        t.x.set(r.px.get());
        t.y.set(r.py.get());
        t.z.set(r.pz.get());
        t.ax.set(r.x.get());
        t.ay.set(r.y.get());
        t.az.set(r.z.get());
        if Key::LINEUP.held(&self.g.win) {
            if t.nx.get().abs() < 0.5 { t.x.set(round(t.x.get() * 4.) as f64 / 4.); }
            if t.ny.get().abs() < 0.5 { t.y.set(round(t.y.get() * 4.) as f64 / 4.); }
            if t.nz.get().abs() < 0.5 { t.z.set(round(t.z.get() * 4.) as f64 / 4.); }
        }
        // on the floor its front looks at whoever puts it there, on a wall it hangs straight
        let face: f64 = round((-self.g.player.peek().yaw.get().sin()).atan2(self.g.player.peek().yaw.get().cos()) / (PI / 12.)) as f64 * (PI / 12.);
        t.yaw.set(if t.ny.get().abs() < 0.5 { self.yaw.get() } else { face + self.yaw.get() });
        if !t.settle(&self.g.gear) { return; }
        self.ghost.set(t.clone());
        self.fits.set(self.room(&t) && (self.g.creative.get() || self.all.size() < Decor::MOST));
    }
    /// Nothing solid where its middle is.
    pub fn room(&self, t: &Ref<Thing>) -> bool { !self.solid_at(t.cx.get(), t.cy.get(), t.cz.get()) }
    pub fn solid_at(&self, x: f64, y: f64, z: f64) -> bool { self.g.world.peek().solid_at(x, y, z) }
    /// The thing somebody looks at, nearer than max.
    pub fn at(&self, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64, mut max: f64) -> Ref<Thing> {
        let mut best: Ref<Thing> = Ref::NULL;
        for t in self.all.look() {
            let x: f64 = t.x.get() - ox;
            let y: f64 = t.y.get() - oy;
            let z: f64 = t.z.get() - oz;
            if x * x + y * y + z * z > 90. { continue; }
            let d: f64 = t.ray(ox, oy, oz, dx, dy, dz);
            if d >= 0. && d < max {
                max = d;
                best = t.clone();
            }
        }
        best
    }
    pub fn take(&self, t: &Ref<Thing>) {
        self.all.remove(t);
        self.facing.set(Ref::NULL);
        if !self.g.creative.get() && self.g.player.peek().bag.add(t.s.peek()) > 0 { self.g.drop_(t.s.peek(), t.cx.get(), t.cy.get(), t.cz.get(), 0., 1., 0.); }
        self.g.sound.ui(&s!("pickup"), 0.6, 1.);
        self.g.fx.burst(Fx::SPARK, 5, t.cx.get(), t.cy.get(), t.cz.get(), 0.1, 0.6, 0.04, 0.4, 0xffffe8b0_u32 as i32, 1.5, 0.);
    }
    // ------------------------------------------------------------ every frame
    /// Looks after a few things at a time: whatever lost its hold falls down.
    pub fn update(&self) {
        {
            let mut k: i32 = min(self.all.size(), 24);
            while k > 0 && !self.all.is_empty() {
                'c1: {
                    self.next.set((self.next.get() + 1) % self.all.size());
                    let t: Ref<Thing> = self.all.get(self.next.get());
                    if !self.g.world.peek().ready(t.x.get(), t.z.get()) { break 'c1; }
                    if self.g.world.peek().solid_at(t.x.get() - t.nx.get() * 0.015, t.y.get() - t.ny.get() * 0.015, t.z.get() - t.nz.get() * 0.015)
                        && !(!t.q.peek().is_null() && self.solid_at(t.cx.get(), t.cy.get(), t.cz.get())) { break 'c1; }
                    self.all.remove_at(self.next.get());
                    if t == self.facing.get() { self.facing.set(Ref::NULL); }
                    self.g.drop_(t.s.peek(), t.x.get() + t.nx.get() * 0.3, t.y.get() + rt::names::max(0., t.ny.get()) * 0.3 + 0.05, t.z.get()
                        + t.nz.get() * 0.3, t.nx.get() * 0.5, 0.6, t.nz.get() * 0.5);
                    self.g.sound.at(&s!("cloth"), t.x.get(), t.y.get(), t.z.get(), 0.5, 1.);
                }
                k -= 1;
            }
        }
    }
    pub fn draw(&self, clock: f64) {
        let c: Ref<Camera> = self.g.cam.clone();
        let fx: f64 = c.fx();
        let fy: f64 = c.fy();
        let fz: f64 = c.fz();
        let mut lights: i32 = 0;
        for t in self.all.iter() {
            let x: f64 = t.x.get() - c.x.get();
            let y: f64 = t.y.get() - c.y.get();
            let z: f64 = t.z.get() - c.z.get();
            let d: f64 = x * x + y * y + z * z;
            if d > (110 * 110) as f64 { continue; }
            if !t.settle(&self.g.gear) { continue; }
            let size: f64 = t.scale(t.l.peek());
            let far: f64 = 26. + size * 60.;
            if d > far * far || x * fx + y * fy + z * fz < -size - 3. { continue; }
            self.one(&t, 0., if t == self.facing.get() { 0.16 } else { 0. });
            if lights < 14 && d < (45 * 45) as f64 && Blocks::block(t.s.peek().id.get()) {
                let e: i32 = rt::names::max(Blocks::st().EMW[t.s.peek().id.get()] as i32, Blocks::st().EMC[t.s.peek().id.get()] as i32);
                if e > 5 {
                    lights += 1;
                    let w: bool = Blocks::st().EMW[t.s.peek().id.get()] as i32 >= Blocks::st().EMC[t.s.peek().id.get()] as i32;
                    let p: f64 = e as f64 / 15. * 1.1;
                    self.g.light(t.cx.get() + t.nx.get() * 0.1, t.cy.get() + t.ny.get() * 0.1, t.cz.get() + t.nz.get() * 0.1, if w { p } else { p * 0.45 },
                        if w { p * 0.66 } else { p * 0.92 }, if w { p * 0.33 } else { p }, 4. + e as f64 * 0.4);
                }
            }
        }
        if self.on.get() && !self.ghost.peek().is_null() {
            self.one(&self.ghost.get(), if self.fits.get() { 0. } else { 0.6 }, (0.30 + 0.12 * (clock * 5.).sin()) as f32);
        }
    }
    pub fn one(&self, t: &Ref<Thing>, hurt: f32, glow: f32) {
        let c: Ref<Camera> = self.g.cam.clone();
        let k: f64 = t.scale(t.l.peek());
        if !t.s.peek().tool.peek().is_null() && t.s.peek().tool.peek().type_.get() == items::Type::FLAIL {
            self.flail(t, k / t.l.peek().size.get() as f64, hurt, glow);
            return;
        }
        self.g.gear.draw_9(t.l.peek(), t.cx.get() - c.x.get(), t.cy.get() - c.y.get(), t.cz.get() - c.z.get(), t.q.peek(), k, hurt, -1., glow);
        if t.l.peek().pair.get() {
            let o: Arr<f64> = Q::rot(t.q.peek(), 0., 0.16 * k, 0.);
            self.g.gear.draw_9(t.l.peek(), t.cx.get() + o[0] - c.x.get(), t.cy.get() + o[1] - c.y.get(), t.cz.get() + o[2] - c.z.get(), &Q::mul(t.q.peek(),
                &Q::axis(1., 0., 0., 0.35)), k, hurt, -1., glow);
        }
    }
    /// The ball of a flail lies beside its handle, with the chain between them.
    pub fn flail(&self, t: &Ref<Thing>, k: f64, hurt: f32, glow: f32) {
        let c: Ref<Camera> = self.g.cam.clone();
        let l: Ref<gear::Look> = t.l.get();
        self.g.gear.draw_9(&l, t.cx.get() - c.x.get(), t.cy.get() - c.y.get(), t.cz.get() - c.z.get(), t.q.peek(), k * l.size.get() as f64, hurt, -1., glow);
        let a: Arr<f64> = Q::rot(t.q.peek(), -l.cx.get() as f64 * k, -l.cy.get() as f64 * k, (l.ring_z.get() - l.cz.get() as f64) * k);
        let b: Ref<gear::Look> = self.g.gear.ball(&t.s.peek().tool.get());
        let n: Ref<gear::Look> = self.g.gear.link();
        if b.is_null() || n.is_null() { return; }
        let mut e: Arr<f64> = Default::default();
        if t.pose.get() == Decor::FLAT && t.ny.get().abs() > 0.5 { e = Q::rot(t.q.peek(), 0., -0.34 * k, -0.12 * k); } else { e = arr![0., -0.36 * k, 0.]; }
        for i in 1..7 {
            let u: f64 = i as f64 / 7.;
            self.g.gear.draw_9(&n, t.cx.get() + a[0] + e[0] * u - c.x.get(), t.cy.get() + a[1] + e[1] * u - c.y.get(), t.cz.get() + a[2]
                + e[2] * u - c.z.get(), &Q::mul(&Q::between(0., 0., 1., e[0], e[1], e[2]), &Q::axis(0., 0., 1., i as f64 * PI / 2.)), n.size.get() as f64 * k,
                hurt, -1., glow);
        }
        self.g.gear.draw_9(&b, t.cx.get() + a[0] + e[0] - c.x.get(), t.cy.get() + a[1] + e[1] - c.y.get(), t.cz.get() + a[2] + e[2] - c.z.get(), t.q.peek(),
            b.size.get() as f64 * k, hurt, -1., glow);
    }
    // ------------------------------------------------------------ saving, in a file of its own so that older worlds stay readable
    pub fn save(&self, dir: &Path) {
        let t: Path = dir.resolve(&s!("decor.tmp"));
        {
            let end = attempt(|| -> Flow<()> {
                let o: Output = Output::create(&t).packed();
                let end = attempt(|| -> Flow<()> {
                    o.write_int(0x48504431);
                    o.write_int(self.all.size());
                    for i in self.all.look() {
                        Bag::write_2(&o, i.s.peek());
                        for v in arr![i.x.get(), i.y.get(), i.z.get(), i.yaw.get(), i.nx.get(), i.ny.get(), i.nz.get()].iter() { o.write_double(v); }
                        o.write_byte(i.pose.get());
                        o.write_byte(i.size.get());
                        o.write_int(i.ax.get());
                        o.write_int(i.ay.get());
                        o.write_int(i.az.get());
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                o.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        Files::replace(&t, &dir.resolve(&s!("decor.dat")));
    }
    pub fn load(&self, dir: &Path) {
        self.all.clear();
        let f: Path = dir.resolve(&s!("decor.dat"));
        if !Files::is_regular_file(&f) { return; }
        {
            let end = attempt(|| -> Flow<()> {
                let i: Input = Input::open(&f).unpacked();
                let end = attempt(|| -> Flow<()> {
                    if i.read_int() != 0x48504431 { Ex::text(ExKind::Io, &s!("not a list of decorations")).throw(); }
                    for n in (1..=i.read_int()).rev() {
                        let t: Ref<Thing> = Thing::new();
                        t.s.set(Bag::read(&i));
                        t.x.set(i.read_double());
                        t.y.set(i.read_double());
                        t.z.set(i.read_double());
                        t.yaw.set(i.read_double());
                        t.nx.set(i.read_double());
                        t.ny.set(i.read_double());
                        t.nz.set(i.read_double());
                        t.pose.set(i.read_byte() as i32);
                        t.size.set(rt::names::max(0, min(Decor::st().SIZES.len() - 1, i.read_byte() as i32)));
                        t.ax.set(i.read_int());
                        t.ay.set(i.read_int());
                        t.az.set(i.read_int());
                        if !t.s.peek().is_null() { self.all.add(t.clone()); }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                i.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&s!("could not read the decorations"), &e); }
                Err(e) => e.throw(),
            }
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Thing {
    pub s: Var<Ref<items::Stack>>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub yaw: Var<f64>,
    pub nx: Var<f64>,
    pub ny: Var<f64>,
    pub nz: Var<f64>,
    pub pose: Var<i32>,
    pub size: Var<i32>,
    pub ax: Var<i32>,
    pub ay: Var<i32>,
    pub az: Var<i32>,
    /// Of the look, once it is known.
    pub q: Var<Arr<f64>>,
    pub cx: Var<f64>,
    pub cy: Var<f64>,
    pub cz: Var<f64>,
    pub l: Var<Ref<gear::Look>>,
    /// Half its extent in its own directions.
    pub hx: Var<f64>,
    pub hy: Var<f64>,
    pub hz: Var<f64>,
}
impl rt::Obj for Thing {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 182, name: "hp.Decor$Thing", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.q, to);
        rt::cycles::see(&self.l, to);
    }
}
#[allow(dead_code)]
impl Thing {
    pub fn new() -> Ref<Thing> {
        let it = Ref::<Thing>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.size.set(2); }
    pub fn scale(&self, k: &Ref<gear::Look>) -> f64 { Decor::natural(self.s.peek(), k) * Decor::st().SIZES[self.size.get()] }
    /// Works out the turn and the middle from where it touches.
    pub fn settle(&self, g: &Ref<Gear>) -> bool {
        let k: Ref<gear::Look> = g.of(&self.s.get());
        if k.is_null() || k.size.get() <= 0. { return false; }
        if k == self.l.get() && !self.q.peek().is_null() { return true; }
        self.l.set(k.clone());
        let f: Arr<Arr<f64>> = Decor::axes(self.s.peek());
        let n: Arr<f64> = arr![self.nx.get(), self.ny.get(), self.nz.get()];
        let wall: bool = self.ny.get().abs() < 0.5;
        let mut t: Arr<f64> = Default::default();
        let sy: f64 = self.yaw.get().sin();
        let cy: f64 = self.yaw.get().cos();
        if wall {
            let rx: f64 = self.nz.get();
            let rz: f64 = -self.nx.get();
            t = arr![rx * sy, cy, rz * sy];
        } else { t = arr![sy, 0., cy]; }
        let mut up: Arr<f64> = Default::default();
        let mut front: Arr<f64> = Default::default();
        if wall {
            front = n.clone();
            up = if self.pose.get() == Decor::OVER { arr![-t[0], -t[1], -t[2]] } else if self.pose.get() == Decor::FLAT { arr![n[1] * t[2] - n[2] * t[1],
                n[2] * t[0] - n[0] * t[2], n[0] * t[1] - n[1] * t[0]] } else { t.clone() };
        } else if self.pose.get() == Decor::FLAT {
            front = n.clone();
            up = t.clone();
        } else {
            let w: f64 = (if self.pose.get() == Decor::OVER { -1 } else { 1 }) as f64;
            up = arr![0., w, 0.];
            front = t.clone();
        }
        // first the turn that takes x to the front and z up, then the thing's own front and top to x and z
        let world: Arr<f64> = Q::frame(&front, &up);
        let own: Arr<f64> = Q::frame(&f[0], &f[1]);
        self.q.set(Q::mul(&world, &Q::inv(&own)));
        let m: f64 = self.scale(self.l.peek()) / self.l.peek().size.get() as f64;
        self.hx.set(self.l.peek().dx.get() / 2. * m);
        self.hy.set(self.l.peek().dy.get() / 2. * m);
        self.hz.set(self.l.peek().dz.get() / 2. * m);
        let mut out: f64 = 0.;
        let e: Arr<Arr<f64>> = arr![Q::rot(self.q.peek(), 1., 0., 0.), Q::rot(self.q.peek(), 0., 1., 0.), Q::rot(self.q.peek(), 0., 0., 1.)];
        let h: Arr<f64> = arr![self.hx.get(), self.hy.get(), self.hz.get()];
        for i in 0_i32..3 { out += (e[i][0] * n[0] + e[i][1] * n[1] + e[i][2] * n[2]).abs() * h[i]; }
        // blades that stand on their tip go into the ground a little
        let sink: f64 = if !self.s.peek().tool.peek().is_null() && self.pose.get() != Decor::FLAT && self.ny.get() > 0.5 { min(0.10,
            out * 0.16) } else { 0.002 };
        self.cx.set(self.x.get() + self.nx.get() * (out - sink));
        self.cy_(self.y.get() + self.ny.get() * (out - sink));
        self.cz.set(self.z.get() + self.nz.get() * (out - sink));
        true
    }
    pub fn cy_(&self, v: f64) { self.cy.set(v); }
    /// Where a ray meets its box, or -1.
    pub fn ray(&self, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64) -> f64 {
        if self.q.peek().is_null() { return -1.; }
        let i: Arr<f64> = Q::inv(self.q.peek());
        let o: Arr<f64> = Q::rot(&i, ox - self.cx.get(), oy - self.cy.get(), oz - self.cz.get());
        let d: Arr<f64> = Q::rot(&i, dx, dy, dz);
        let h: Arr<f64> = arr![rt::names::max(self.hx.get(), 0.05), rt::names::max(self.hy.get(), 0.05), rt::names::max(self.hz.get(), 0.05)];
        let mut a: f64 = 0.;
        let mut b: f64 = 99.;
        for k in 0_i32..3 {
            if d[k].abs() < 1e-9 {
                if o[k].abs() > h[k] { return -1.; }
                continue;
            }
            let u: f64 = (-h[k] - o[k]) / d[k];
            let v: f64 = (h[k] - o[k]) / d[k];
            a = rt::names::max(a, min(u, v));
            b = min(b, rt::names::max(u, v));
        }
        if a > b { -1. } else { a }
    }
}

