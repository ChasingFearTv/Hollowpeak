#[allow(unused_imports)]
use crate::prelude::*;

/// Looks of everything held, dropped or shown as an icon. Weapons lie along +z with the grip at the origin and the edge towards -y.
#[derive(Default)]
#[repr(C)]
pub struct Gear {
    pub made: Fin<Map<Str, Ref<Look>>>,
    pub R: Fin<Ref<Renderer>>,
    pub icons: Fin<Map<Str, i32>>,
    /// Models from art/models that were already laid onto the game's shape.
    pub own: Fin<Map<Str, Ref<models::Made>>>,
    // All metals using one GLB share the same fitted pair. Use one stable
    // reference pose so the first item equipped cannot change the grip.
    pub tools: Fin<Map<Str, Ref<Look>>>,
    /// Where clothing models come from.
    pub cast: Var<Ref<Cast>>,
    pub link: Var<Ref<Look>>,
    // ---- drawing helpers
    pub m: Fin<Arr<f32>>,
    pub owner: Fin<Arr<Str>>,
    pub used: Fin<Arr<i64>>,
    pub painted: Fin<Arr<bool>>,
    pub jobs: Fin<Arr<Ref<Job>>>,
    pub queue: Fin<Deque<i32>>,
    pub next: Var<i32>,
    pub turn: Var<i64>,
}
impl rt::Obj for Gear {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 232, name: "hp.Gear", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.made, to);
        rt::cycles::see(&self.R, to);
        rt::cycles::see(&self.icons, to);
        rt::cycles::see(&self.own, to);
        rt::cycles::see(&self.tools, to);
        rt::cycles::see(&self.cast, to);
        rt::cycles::see(&self.link, to);
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.owner, to);
        rt::cycles::see(&self.used, to);
        rt::cycles::see(&self.painted, to);
        rt::cycles::see(&self.jobs, to);
        rt::cycles::see(&self.queue, to);
    }
}
/// What all of `Gear` share.
#[derive(Default)]
pub struct GearStatics {
    pub done: Var<Ref<Renderer>>,
    pub PESO_COLOR: Fin<Arr<i32>>,
    /// For pictures: very long shafts become a little shorter and thin parts a little thicker, or they would be scratches in a slot; blades keep their true
    /// shape. Per type: where the head begins, length left of the shaft, thickness of shaft and head, length of the head.
    pub STOCKY: Fin<Arr<Arr<f64>>>,
    /// Fittings and leather by rarity: dull iron, brass, silver, gold, white gold.
    pub TRIM: Fin<Arr<i32>>,
    pub WRAP: Fin<Arr<i32>>,
    /// How a thing is turned in its picture, so that its broad side faces the viewer.
    pub SHIELD: Fin<Arr<f64>>,
    pub THING: Fin<Arr<f64>>,
    pub SLICE: Fin<Arr<f64>>,
}
static GEAR_STATICS: rt::shared::Statics<GearStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Gear {
    pub const CELLS: i32 = 1024;
    #[inline]
    pub fn st() -> &'static GearStatics { GEAR_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GearStatics) {
        Fin::init(&st.PESO_COLOR, arr![0xe6ecf2, 0x4fd066, 0x3f92ff, 0xa95cff, 0xffa824]);
        Fin::init(&st.STOCKY, Arr::<Arr<f64>>::new(items::Type::values().len()));
        {
            Gear::s(items::Type::PICK, &arr![0.50, 0.85, 1.25, 1.05, 1.00]);
            Gear::s(items::Type::AXE, &arr![0.44, 0.85, 1.25, 1.08, 1.00]);
            Gear::s(items::Type::SHOVEL, &arr![0.60, 0.75, 1.35, 1.20, 1.05]);
            Gear::s(items::Type::HAMMER, &arr![0.72, 0.65, 1.30, 1.10, 1.10]);
            Gear::s(items::Type::SWORD, &arr![0.10, 1.00, 1.15, 1.15, 0.95]);
            Gear::s(items::Type::RAPIER, &arr![0.11, 1.00, 1.25, 1.45, 0.85]);
            Gear::s(items::Type::GREATSWORD, &arr![0.10, 0.85, 1.30, 1.20, 0.85]);
            Gear::s(items::Type::DAGGERS, &arr![0.07, 1.00, 1.10, 1.10, 1.00]);
            Gear::s(items::Type::GREATAXE, &arr![0.66, 0.65, 1.35, 1.02, 1.02]);
            Gear::s(items::Type::MACE, &arr![0.50, 0.80, 1.30, 1.15, 1.15]);
            Gear::s(items::Type::SPEAR, &arr![1.12, 0.45, 1.55, 1.60, 1.15]);
            Gear::s(items::Type::STAFF, &arr![0.74, 0.55, 1.45, 1.35, 1.20]);
            Gear::s(items::Type::SCYTHE, &arr![0.60, 0.70, 1.35, 1.12, 1.00]);
            Gear::s(items::Type::RIFLE, &arr![0.16, 1.00, 1.10, 1.15, 0.85]);
            Gear::s(items::Type::SCATTER, &arr![0.12, 1.00, 1.10, 1.15, 0.88]);
            Gear::s(items::Type::HALBERD, &arr![0.80, 0.60, 1.45, 1.20, 1.10]);
        }
        Fin::init(&st.TRIM, arr![0x827b70, 0xc89a48, 0xccd8e8, 0xf2c24e, 0xfff2cc]);
        Fin::init(&st.WRAP, arr![0x5a3626, 0x6e3c24, 0x2a4a86, 0x5c2c86, 0xa42a22]);
        Fin::init(&st.SHIELD, Q::mul(&Q::axis(0., 1., 0., -PI / 2. + 0.32), &Q::axis(1., 0., 0., -PI / 2.)));
        Fin::init(&st.THING, Q::euler(-0.5, 0.35, 0.2));
        Fin::init(&st.SLICE, Q::euler(-0.35, -1.05, 0.25));
    }
    pub fn new(r: &Ref<Renderer>) -> Ref<Gear> {
        let it = Ref::<Gear>::alloc(); it.construct(r); it
    }
    pub fn construct(&self, r: &Ref<Renderer>) {
        Fin::init(&self.made, Map::new());
        Fin::init(&self.icons, Map::new());
        Fin::init(&self.own, Map::new());
        Fin::init(&self.tools, Map::new());
        Fin::init(&self.m, Arr::<f32>::new(12 * 128));
        Fin::init(&self.owner, Arr::<Str>::new(Gear::CELLS));
        Fin::init(&self.used, Arr::<i64>::new(Gear::CELLS));
        Fin::init(&self.painted, Arr::<bool>::new(Gear::CELLS));
        Fin::init(&self.jobs, Arr::<Ref<Job>>::new(Gear::CELLS));
        Fin::init(&self.queue, Deque::new());
        self.next.set(1);
        Fin::init(&self.R, r.clone());
        Gear::prepare(r);
        Den::prepare(&me(self));
        Furniture::prepare(&me(self));
    }
    /// Loads the painted parts and everybody's models; has to come before the first creature is shaped.
    pub fn prepare(r: &Ref<Renderer>) {
        if Gear::st().done.get() == *r { return; }
        Gear::st().done.set(r.clone());
        Relief::load(&Gpu::st().res.peek().resolve(&s!("gear")));
        Relief::upload(r);
    }
    /// The same, wider or narrower and in the colour of a dye.
    pub fn stand_9(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, wide: f64, s: f64, near: bool, dye: i32) {
        Pose::put(&self.m, 0, q, x, y, z, 0., 0., 0., wide, s, s);
        self.R.bodies.draw_15(&(if near { l.mesh.get() } else { l.far.get() }), &self.m, -1, 0, 0, &Arr::NULL, dye, 0xffffff, 0, 0., 0., 0., -1., 0, 0);
    }
    /// Draws a piece of furniture at the place its own origin has.
    pub fn stand(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, s: f64, near: bool) {
        Pose::put(&self.m, 0, q, x, y, z, 0., 0., 0., s, s, s);
        self.R.bodies.draw_15(&(if near { l.mesh.get() } else { l.far.get() }), &self.m, -1, 0, 0, &Arr::NULL, l.a.get(), l.b.get(), 0, 0., 0., 0., -1., 0, 0);
    }
    pub fn dark(c: i32, k: f64) -> i32 {
        min(255, ((c >> 16 & 255) as f64 * k) as i32) << 16 | min(255, ((c >> 8 & 255) as f64 * k) as i32) << 8 | min(255, ((c & 255) as f64 * k) as i32)
    }
    /// The headstone that stands where the hero fell.
    pub fn grave(&self) -> Ref<Look> {
        self.made.compute_if_absent(s!("grave"), |k: &Str| {
            let s: Ref<Shape> = Shape::new();
            Marks::stone(&s);
            return self.own(&Gear::finish(&s), models::How::UPRIGHT, &arr![s!("Tombstone")]);
        })
    }
    pub fn finish(s: &Ref<Shape>) -> Ref<Look> {
        let l: Ref<Look> = Look::new();
        let b: Arr<f64> = s.bounds();
        l.cx.set((b[0] + b[3]) as f32 / 2.);
        l.cy.set((b[1] + b[4]) as f32 / 2.);
        l.cz.set((b[2] + b[5]) as f32 / 2.);
        l.dx.set(b[3] - b[0]);
        l.dy.set(b[4] - b[1]);
        l.dz.set(b[5] - b[2]);
        l.size.set(max(b[5] - b[2], max(b[4] - b[1], b[3] - b[0])) as f32);
        l.mesh.set(s.build());
        l
    }
    // Puts the first of these models that exists in place of a look's own shape.
    /// A piece of the lizard folk's furniture in its true size: middle of the floor, or of the wall's foot, at the middle of its block.
    pub fn den(&self, q: Den) -> Ref<Look> {
        if !Models::has(&q.name) { return Ref::NULL; }
        let s: Ref<Shape> = Shape::new();
        let b: Arr<f64> = Models::box_(&q.name);
        let w: f64 = if q.w.get() > 0. { q.w.get() } else { b[3] - b[0] };
        let d: f64 = if q.d.get() > 0. { q.d.get() } else { b[5] - b[2] };
        let z: f64 = if q.how.get() == 1 { -0.5 + d / 2. } else { 0. };
        s.paint(Sculpt::CLOTH, 0x808080).box_(0., q.h.get() / 2., z, w / 2., q.h.get() / 2., d / 2.);
        self.own(&Gear::finish(&s), models::How::FACING, &arr![q.name.clone()])
    }
    /// A model that is laid nowhere: it keeps the size and the origin of its file. What its picture marks as cloth takes a dye.
    pub fn kit(&self, name: &Str) -> Ref<Look> {
        let s: Ref<Shape> = Shape::new();
        let b: Arr<f64> = Models::box_(name);
        s.paint(Sculpt::CLOTH, 0x808080).box_((b[0] + b[3]) / 2., (b[1] + b[4]) / 2., (b[2] + b[5]) / 2., (b[3] - b[0]) / 2., (b[4] - b[1]) / 2.,
            (b[5] - b[2]) / 2.);
        let l: Ref<Look> = Gear::finish(&s);
        let m: Ref<models::Made> = Models::fit_4(name, l.mesh.peek(), models::How::FACING, 900);
        if m.is_null() || m.far.is_null() { return Ref::NULL; }
        for q in (if m.near == m.far { arr![m.near.clone()] } else { arr![m.near.clone(), m.far.clone()] }).iter() {
            {
                let mut i: i32 = 7;
                while i < q.v.peek().len() {
                    q.v.peek().or(i, 1_i32 << 10);
                    i += Bodies::VERT;
                }
            }
        }
        l.own.set(true);
        l.mesh.set(m.near.clone());
        l.far.set(m.far.clone());
        l.a.set(l.b.put(0xffffff));
        l
    }
    pub fn own(&self, l: &Ref<Look>, how: models::How, names: &Arr<Str>) -> Ref<Look> {
        if l.is_null() { return Ref::NULL; }
        for n in names.slice() {
            if Models::has(n) {
                let m: Ref<models::Made> = self.own.compute_if_absent(n.clone(), |k: &Str| Models::fit(k, l.mesh.peek(), how));
                if m.is_null() { return l.clone(); }
                l.own.set(true);
                l.model_name.set(n.clone());
                let b: Arr<f32> = m.box_.clone();
                l.mesh.set(m.near.clone());
                l.far.set(m.far.clone());
                l.a.set(l.b.put(0xffffff));
                l.cx.set((b[0] + b[3]) / 2.);
                l.cy.set((b[1] + b[4]) / 2.);
                l.cz.set((b[2] + b[5]) / 2.);
                l.dx.set((b[3] - b[0]) as f64);
                l.dy.set((b[4] - b[1]) as f64);
                l.dz.set((b[5] - b[2]) as f64);
                l.size.set(max(l.dx.get(), max(l.dy.get(), l.dz.get())) as f32);
                return l.clone();
            }
        }
        l.clone()
    }
    /// What a weapon's model may be called.
    pub fn called(t: &Ref<items::Tool>) -> Arr<Str> {
        let h: Str = Items::st().HEADS[t.head.get()].clone().name.clone();
        if t.type_.get() == items::Type::FLAIL { Arr::<Str>::new(0) } else if Arms::special(t.head.get()) { arr![t.name.get(), cat!(h,
            t.type_.get().label)] } else if t.type_.get() == items::Type::SWORD && h.equals(&s!("Nightglass")) { arr![t.name.get(), cat!(h,
            t.type_.get().label), s!("Dusk Falchion"), t.type_.get().label.clone()] } else { arr![t.name.get(), cat!(h, t.type_.get().label),
            t.type_.get().label.clone()] }
    }
    pub fn tool(&self, t: &Ref<items::Tool>) -> Ref<Look> {
        self.made.compute_if_absent(t.key(), |k: &Str| {
            let l: Ref<Look> = Gear::weapon(t);
            for name in Gear::called(t).iter() {
                if Models::has(&name) {
                    let fitted: Ref<Look> = self.tools.compute_if_absent(cat!(t.type_.get(), ":", Pictures::key(&name)), |id: &Str| {
                        let ref_: Ref<Look> = Gear::weapon(&items::Tool::new(t.type_.get(), 3, 2, 0));
                        self.own(&ref_, if t.type_.get().gun() { models::How::GUN } else { models::How::HELD }, &arr![name.clone()]);
                        if !ref_.own.get() { return Ref::NULL; }
                        Grips::fit(&ref_, t.type_.get());
                        return ref_.clone();
                    });
                    if fitted.is_null() { continue; }
                    l.mesh.set(fitted.mesh.get());
                    l.far.set(fitted.far.get());
                    l.own.set(true);
                    l.model_name.set(name.clone());
                    l.radius.set(fitted.radius.get());
                    l.muzzle_y.set(fitted.muzzle_y.get());
                    l.muzzle_z.set(fitted.muzzle_z.get());
                    l.cx.set(fitted.cx.get());
                    l.cy.set(fitted.cy.get());
                    l.cz.set(fitted.cz.get());
                    l.dx.set(fitted.dx.get());
                    l.dy.set(fitted.dy.get());
                    l.dz.set(fitted.dz.get());
                    l.size.set(fitted.size.get());
                    l.a.set(Arms::metal(t.head.get()));
                    l.b.set(0xffffff);
                    break;
                }
            }
            if !l.own.get() { Grips::fit(&l, t.type_.get()); }
            l.aura.set(t.rarity.get().aura());
            return l.clone();
        })
    }
    pub fn of(&self, s: &Ref<items::Stack>) -> Ref<Look> {
        if s.id.get() == Items::PESO { self.peso(Peso::step(s.n.get())) } else if !s.tool.peek().is_null() { self.tool(&s.tool.get()) } else if !s.wear.peek().is_null() { self.wear(&s.wear.get()) } else { self.item(s.id.get()) }
    }
    /// Clothing and armor as a thing on its own, in the pose it was sculpted in; null while it is still being made.
    pub fn wear(&self, w: &Ref<Wear>) -> Ref<Look> {
        if w.slot.get() == wear::Slot::SHIELD { return self.shield(w); }
        let mut l: Ref<Look> = self.made.get(&w.key());
        if !l.is_null() { return l; }
        let m: Ref<cast::Model> = self.cast.get().wearable(0, w);
        if m.is_null() { return Ref::NULL; }
        l = Look::new();
        l.mesh.set(m.near.get());
        let b: Arr<f32> = m.bounds();
        l.cx.set((b[0] + b[3]) / 2.);
        l.cy.set((b[1] + b[4]) / 2.);
        l.cz.set((b[2] + b[5]) / 2.);
        l.dx.set((b[3] - b[0]) as f64);
        l.dy.set((b[4] - b[1]) as f64);
        l.dz.set((b[5] - b[2]) as f64);
        l.size.set(max(l.dx.get(), max(l.dy.get(), l.dz.get())) as f32);
        l.a.set(w.color());
        l.b.set(w.trim());
        l.c.set(w.glow());
        l.aura.set(w.rarity.get().aura());
        self.made.put_quiet(w.key(), l.clone());
        l
    }
    /// A pesoGem of one of the five colours.
    pub fn peso(&self, step: i32) -> Ref<Look> {
        self.made.compute_if_absent(cat!("peso", step), |k: &Str| {
            let s: Ref<Shape> = Shape::new();
            Gear::money(&s, step);
            let l: Ref<Look> = Gear::finish(&s);
            l.aura.set(Rarity::at(step).aura());
            return l.clone();
        })
    }
    /// An eight-sided cut stone with a rim of metal; richer ones are bigger, and the golden one wears a little crown of sparks.
    pub fn money(s: &Ref<Shape>, step: i32) {
        let c: i32 = Gear::st().PESO_COLOR[step];
        let k: f64 = 0.84 + step as f64 * 0.05;
        s.paint(Sculpt::GLOSS, c).glow(0.22 + step as f64 * 0.10).lathe(8, 1.28, 1., &arr![-0.125 * k, 0., -0.125 * k, 0.135 * k, -0.035 * k, 0.255 * k,
            0.035 * k, 0.255 * k, 0.125 * k, 0.135 * k, 0.125 * k, 0.]);
        s.paint(Sculpt::METAL, if step == 4 { 0xffe9b0 } else if step == 0 { 0x9aa2ac } else { 0xf2cf72 }).glow(0.).lathe(8, 1.28, 1., &arr![-0.040 * k,
            0.250 * k, -0.032 * k, 0.285 * k, 0.032 * k, 0.285 * k, 0.040 * k, 0.250 * k]);
        s.paint(Sculpt::GLOW, Gear::mixed(c, 0xffffff, 0.55)).glow(0.5 + step as f64 * 0.1);
        for f in (-1..=1).step_by(2) { s.at(0., 0., f as f64 * 0.128 * k).gem(0., 0., 0., 0.052 * k); }
        s.at(0., 0., 0.);
        if step == 4 {
            for i in 0..6 {
                let a: f64 = i as f64 * 1.0472;
                s.gem(a.cos() * 0.32, a.sin() * 0.40, 0., 0.022);
            }
        }
    }
    pub fn mixed(a: i32, b: i32, t: f64) -> i32 {
        let mut r: i32 = 0;
        for q in (0..24).step_by(8) { r |= (((a >> q & 255) as f64 * (1. - t) + (b >> q & 255) as f64 * t) as i32) << q; }
        r
    }
    pub fn item(&self, id: i32) -> Ref<Look> {
        self.made.compute_if_absent(cat!("i", id), |k: &Str| {
            let l: Ref<Look> = self.own(&(if id >= Blocks::LIB0 { self.shaped(Blocks::form(id,
                Blocks::S_CUBE)) } else if id < 256 { Gear::block(id) } else { Gear::thing(id) }), if id < 256 && Furniture::st().TRUE[id] || Home::is(id)
                || Set::of([s!("Enchanter"), s!("Furnace"), s!("Workbench"), s!("Bed"), s!("Chest"), s!("Chair"), s!("Lectern"), s!("Lamp Post"),
                s!("Lantern")]).contains(&items::Stack::new_2(id, 1).name()) { models::How::FACING } else { models::How::UPRIGHT }, &arr![if id < 256
                    && Furniture::st().TRUE[id] { Furniture::file(id) } else { items::Stack::new_2(id, 1).name() }, items::Stack::new_2(id,
                    1).name().replace(&s!("'"), &s!(""))]);
            l.aura.set(Rarity::of_1(id).aura());
            return l.clone();
        })
    }
    // ---- forged weapons
    pub fn weapon(t: &Ref<items::Tool>) -> Ref<Look> { Gear::weapon_2(t, false) }
    pub fn s(t: items::Type, v: &Arr<f64>) { Gear::st().STOCKY.set(t.ordinal(), v.clone()); }
    pub fn stocky(t: items::Type) -> Fun<dyn Fn(&Arr<f64>)> {
        let f: Arr<f64> = Gear::st().STOCKY[t.ordinal()].clone();
        if f.is_null() { Default::default() } else {
            {
                let f = f.clone();
                fun!(move |p: &Arr<f64>| {
                    let z: f64 = p[2] - f[0];
                    let e: f64 = Noise::ss(-0.10, 0.06, z);
                    let r: f64 = hypot(p[0], p[1]);
                    let in_: f64 = min(r, 0.035);
                    let k: f64 = if r < 1e-6 { 1. } else { (in_ * (f[2] + (f[3] - f[2]) * e) + (r - in_) * (1. + (f[3] - 1.) * e)) / r };
                    p.mul(0, k);
                    p.mul(1, k);
                    p.set(2, f[0] + z * (if z < 0. { f[1] } else { f[4] }));
                })
            }
        }
    }
    pub fn weapon_2(t: &Ref<items::Tool>, picture: bool) -> Ref<Look> {
        let painted: Ref<Look> = Arms::look(t, &(if picture { Gear::stocky(t.type_.get()) } else { Default::default() }));
        if !painted.is_null() {
            painted.pair.set(t.type_.get() == items::Type::DAGGERS);
            return painted;
        }
        let h: Ref<materials::Head> = Items::st().HEADS[t.head.get()].clone();
        let d: Ref<materials::Handle> = Items::st().HANDLES[t.handle.get()].clone();
        let g: Ref<items::Gem> = Items::st().GEMS[t.gem.get()].clone();
        let hc: i32 = h.color;
        let hm: i32 = h.mat;
        let dc: i32 = d.color;
        let dm: i32 = d.mat;
        let rar: i32 = t.rarity.get().ordinal();
        let wrap: i32 = Gear::st().WRAP[rar];
        let trim: i32 = Gear::st().TRIM[rar];
        let s: Ref<Shape> = Shape::new();
        let big: f64 = 1.;
        let mut mz: f64 = 0.;
        let mut my: f64 = 0.;
        match t.type_.get() {
            items::Type::SWORD => {
                Gear::grip(&s, -0.10, 0.10, 0.014, dm, dc, wrap, trim);
                s.paint(Sculpt::METAL, trim).plate(0.022, 0.35, &arr![0.10, -0.115, 0.135, -0.105, 0.125, 0., 0.135, 0.105, 0.10, 0.115, 0.085, 0.]);
                s.paint(hm, hc).blade(&arr![0.115, -0.040, 0.040, 0.010, 0.20, -0.034, 0.034, 0.010, 0.55, -0.030, 0.030, 0.009, 0.78, -0.034, 0.034, 0.008,
                    0.93, -0.020, 0.020, 0.006, 1., -0.002, 0.002, 0.001]).paint(hm, Gear::dark(hc, 0.62)).blade(&arr![0.12, -0.010, 0.010, 0.0118, 0.62,
                    -0.007, 0.007, 0.0108, 0.70, -0.001, 0.001, 0.003]);
                Gear::gem(&s, &g, 0., 0., 0.112, 0.019);
            }
            items::Type::RAPIER => {
                Gear::grip(&s, -0.10, 0.09, 0.012, dm, dc, wrap, trim);
                s.paint(Sculpt::METAL, trim).lathe(14, 1., 1., &arr![0.075, 0.012, 0.085, 0.052, 0.100, 0.064, 0.118, 0.060, 0.108, 0.020]).bar(6, &arr![0.,
                    -0.055, 0.098, 0.006, 0., -0.075, 0.03, 0.006, 0., -0.055, -0.05, 0.006, 0., -0.012, -0.095, 0.006]);
                s.paint(hm, hc).blade(&arr![0.108, -0.015, 0.015, 0.007, 0.60, -0.011, 0.011, 0.006, 1.05, -0.006, 0.006, 0.004, 1.12, -0.001, 0.001, 0.001]);
                Gear::gem(&s, &g, 0., 0., -0.115, 0.017);
            }
            items::Type::GREATSWORD => {
                Gear::grip(&s, -0.36, 0.10, 0.018, dm, dc, wrap, trim);
                s.paint(Sculpt::METAL, trim).plate(0.032, 0.3, &arr![0.09, -0.165, 0.15, -0.150, 0.135, 0., 0.15, 0.150, 0.09, 0.165, 0.075, 0.]);
                s.paint(hm, hc).blade(&arr![0.12, -0.055, 0.055, 0.015, 0.30, -0.062, 0.062, 0.015, 0.95, -0.056, 0.056, 0.013, 1.28, -0.070, 0.070, 0.011,
                    1.50, -0.030, 0.030, 0.007, 1.58, -0.002, 0.002, 0.001]).paint(hm, Gear::dark(hc, 0.6)).blade(&arr![0.14, -0.020, 0.020, 0.0175, 0.92,
                    -0.014, 0.014, 0.0155, 1.05, -0.002, 0.002, 0.004]);
                Gear::gem(&s, &g, 0., 0., 0.112, 0.028);
            }
            items::Type::DAGGERS => {
                Gear::grip(&s, -0.075, 0.07, 0.013, dm, dc, wrap, trim);
                s.paint(Sculpt::METAL, trim).plate(0.018, 0.35, &arr![0.068, -0.060, 0.092, -0.050, 0.085, 0., 0.092, 0.042, 0.068, 0.050, 0.058, 0.]);
                s.paint(hm, hc).blade(&arr![0.08, -0.030, 0.026, 0.009, 0.20, -0.036, 0.022, 0.008, 0.38, -0.022, 0.024, 0.006, 0.52, 0.012, 0.016, 0.001]);
                Gear::gem(&s, &g, 0., 0., -0.085, 0.014);
            }
            items::Type::AXE => {
                Gear::haft(&s, -0.12, 0.72, 0.016, dm, dc, wrap);
                s.paint(hm, hc).plate(0.030, 0.55, &arr![0.52, 0.030, 0.70, 0.030, 0.735, -0.115, 0.690, -0.225, 0.600, -0.250, 0.500, -0.215, 0.465,
                    -0.105]).paint(hm, Gear::dark(hc, 0.7)).box_(0., 0.040, 0.61, 0.020, 0.022, 0.055);
                s.paint(Sculpt::METAL, trim).lathe(8, 1., 1., &arr![0.70, 0.022, 0.74, 0.018, 0.745, 0.]);
                Gear::gem(&s, &g, 0., -0.06, 0.61, 0.020);
            }
            items::Type::PICK => {
                Gear::haft(&s, -0.12, 0.68, 0.016, dm, dc, wrap);
                s.paint(hm, hc).plate(0.030, 0.42, &arr![0.60, 0., 0.66, -0.02, 0.645, -0.14, 0.575, -0.30, 0.555, -0.295, 0.580, -0.14]).plate(0.030, 0.42,
                    &arr![0.60, 0., 0.575, 0.13, 0.545, 0.27, 0.565, 0.280, 0.640, 0.14, 0.66, 0.02]).paint(hm, Gear::dark(hc, 0.75)).box_(0., 0., 0.625,
                    0.028, 0.045, 0.045);
                Gear::gem(&s, &g, 0., 0., 0.672, 0.018);
            }
            items::Type::SHOVEL => {
                Gear::haft(&s, -0.34, 0.66, 0.015, dm, dc, wrap);
                s.paint(dm, dc).bar(8, &arr![-0.07, 0., -0.34, 0.014, 0.07, 0., -0.34, 0.014]);
                s.paint(hm, Gear::dark(hc, 0.75)).lathe(8, 1., 1., &arr![0.60, 0.020, 0.70, 0.026, 0.72, 0.016]);
                s.paint(hm, hc).box_(0., 0.004, 0.70, 0.085, 0.006, 0.03).face(&arr![-0.085, 0., 0.72], &arr![0.085, 0., 0.72], &arr![0.075, -0.012, 0.92],
                    &arr![-0.075, -0.012, 0.92]).face(&arr![0.085, 0.008, 0.72], &arr![-0.085, 0.008, 0.72], &arr![-0.075, -0.004, 0.92], &arr![0.075, -0.004,
                    0.92]).face(&arr![-0.075, -0.012, 0.92], &arr![0.075, -0.012, 0.92], &arr![0., -0.010, 1.02], &arr![0., -0.010, 1.02]).face(&arr![0.075,
                    -0.004, 0.92], &arr![-0.075, -0.004, 0.92], &arr![0., -0.008, 1.02], &arr![0., -0.008, 1.02]);
                Gear::gem(&s, &g, 0., 0.014, 0.67, 0.017);
            }
            items::Type::HAMMER => {
                Gear::haft(&s, -0.40, 0.98, 0.021, dm, dc, wrap);
                s.paint(hm, hc).box_(0., 0., 0.90, 0.085, 0.175, 0.092).paint(hm, Gear::dark(hc, 0.72)).box_(0., -0.185, 0.90, 0.098, 0.028, 0.105).box_(0.,
                    0.185, 0.90, 0.098, 0.028, 0.105);
                s.paint(Sculpt::METAL, trim).box_(0., 0., 0.90, 0.092, 0.034, 0.099).lathe(8, 1., 1., &arr![0.99, 0.032, 1.03, 0.026, 1.05, 0.]);
                Gear::gem(&s, &g, 0.094, 0., 0.90, 0.034);
                if t.gem.get() > 0 { Gear::gem(&s, &g, -0.094, 0., 0.90, 0.034); }
            }
            items::Type::GREATAXE => {
                Gear::haft(&s, -0.42, 1.10, 0.020, dm, dc, wrap);
                for k in (-1..=1).step_by(2) {
                    s.paint(hm, hc).plate(0.036, 0.55, &arr![0.84, k as f64 * 0.03, 1.06, k as f64 * 0.03, 1.18, k as f64 * 0.17, 1.13, k as f64 * 0.30, 0.98,
                        k as f64 * 0.345, 0.82, k as f64 * 0.30, 0.77, k as f64 * 0.17]);
                }
                s.paint(hm, Gear::dark(hc, 0.65)).box_(0., 0., 0.96, 0.034, 0.050, 0.10);
                s.paint(Sculpt::METAL, trim).lathe(8, 1., 1., &arr![1.08, 0.026, 1.12, 0.030, 1.24, 0.]);
                Gear::gem(&s, &g, 0., 0., 0.96, 0.040);
            }
            items::Type::MACE => {
                Gear::haft(&s, -0.12, 0.62, 0.017, dm, dc, wrap);
                s.paint(hm, Gear::dark(hc, 0.8)).lathe(10, 1., 1., &arr![0.56, 0.024, 0.60, 0.058, 0.70, 0.066, 0.78, 0.050, 0.84, 0.]);
                for k in 0..6 {
                    let a: f64 = k as f64 * PI / 3.;
                    let x: f64 = a.cos();
                    let y: f64 = a.sin();
                    s.paint(hm, hc).bar(5, &arr![x * 0.05, y * 0.05, 0.69, 0.026, x * 0.125, y * 0.125, 0.70, 0.002]).bar(5, &arr![x * 0.045, y * 0.045, 0.76,
                        0.018, x * 0.085, y * 0.085, 0.80, 0.002]);
                }
                Gear::gem(&s, &g, 0., 0., 0.85, 0.020);
            }
            items::Type::SPEAR => {
                Gear::haft(&s, -0.62, 1.28, 0.015, dm, dc, wrap);
                s.paint(Sculpt::METAL, trim).lathe(8, 1., 1., &arr![1.22, 0.024, 1.30, 0.026, 1.33, 0.014]);
                s.paint(hm, hc).blade(&arr![1.31, -0.022, 0.022, 0.010, 1.40, -0.062, 0.062, 0.011, 1.52, -0.040, 0.040, 0.009, 1.70, -0.001, 0.001, 0.001]);
                s.paint(Sculpt::CLOTH, if t.gem.get() > 0 { g.color } else { 0xa8402c }).bar(5, &arr![0., -0.02, 1.24, 0.014, 0., -0.09, 1.17, 0.010, 0.01,
                    -0.16, 1.13, 0.002]);
                Gear::gem(&s, &g, 0., 0., 1.26, 0.024);
            }
            items::Type::STAFF => {
                Gear::haft(&s, -0.80, 0.86, 0.018, dm, dc, wrap);
                s.paint(hm, hc).lathe(10, 1., 1., &arr![0.84, 0.020, 0.88, 0.034, 0.96, 0.034, 1., 0.022, 1.02, 0.]).lathe(10, 1., 1., &arr![-0.92, 0., -0.90,
                    0.024, -0.84, 0.032, -0.78, 0.032, -0.76, 0.018]);
                s.paint(Sculpt::METAL, trim).bar(6, &arr![0., 0.03, 0.98, 0.010, 0., 0.10, 1.06, 0.009, 0., 0.07, 1.18, 0.004]).bar(6, &arr![0., -0.03, 0.98,
                    0.010, 0., -0.10, 1.06, 0.009, 0., -0.07, 1.18, 0.004]);
                if t.gem.get() > 0 { Gear::gem(&s, &g, 0., 0., 1.10, 0.042); }
            }
            items::Type::SCYTHE => {
                Gear::haft(&s, -0.62, 1.12, 0.017, dm, dc, wrap);
                s.paint(dm, dc).bar(6, &arr![0., 0., 0.28, 0.011, 0., -0.10, 0.30, 0.012]);
                s.paint(hm, Gear::dark(hc, 0.7)).box_(0., 0., 1.10, 0.024, 0.036, 0.045);
                let c: Arr<Arr<f64>> = arr![arr![1.12, 0.02, 1.05, 0.02], arr![1.17, -0.18, 1.075, -0.16], arr![1.17, -0.40, 1.05, -0.36], arr![1.08, -0.62,
                    0.97, -0.55], arr![0.90, -0.80, 0.83, -0.72], arr![0.74, -0.88, 0.74, -0.88]];
                s.paint(hm, hc);
                for k in 0..c.len() - 1 {
                    let a: Arr<f64> = c[k].clone();
                    let b: Arr<f64> = c[k + 1].clone();
                    let w: f64 = 0.011;
                    let o0: Arr<f64> = arr![w, a[1], a[0]];
                    let o1: Arr<f64> = arr![w, b[1], b[0]];
                    let e0: Arr<f64> = arr![0., a[3], a[2]];
                    let e1: Arr<f64> = arr![0., b[3], b[2]];
                    let n0: Arr<f64> = arr![-w, a[1], a[0]];
                    let n1: Arr<f64> = arr![-w, b[1], b[0]];
                    s.face(&e0, &e1, &o1, &o0).face(&e1, &e0, &n0, &n1).face(&o0, &o1, &n1, &n0);
                    s.face(&o0, &o1, &e1, &e0).face(&n1, &n0, &e0, &e1);
                }
                Gear::gem(&s, &g, 0., 0.01, 1.16, 0.022);
            }
            items::Type::PISTOL => {
                my = 0.062;
                mz = 0.33;
                s.paint(dm, dc).plate(0.022, 0.30, &arr![0.045, 0.045, -0.045, 0.050, -0.075, -0.060, -0.045, -0.085, 0., -0.075, 0.022, 0.005]);
                s.paint(Sculpt::METAL, trim).box_(0., 0.058, 0.02, 0.020, 0.020, 0.075);
                s.at(0., 0.062, 0.).paint(hm, hc).lathe(10, 1., 1., &arr![0.08, 0., 0.08, 0.022, 0.10, 0.019, 0.27, 0.017, 0.28, 0.023, 0.32, 0.024, 0.32,
                    0.010, 0.30, 0.009]).paint(hm, Gear::dark(hc, 0.6)).lathe(8, 1., 1., &arr![0.02, 0.020, 0.08, 0.020]).at(0., 0., 0.).bar(6, &arr![0.,
                    0.078, -0.045, 0.006, 0., 0.112, -0.062, 0.007, 0., 0.120, -0.045, 0.003]);
                s.paint(Sculpt::METAL, trim).bar(6, &arr![0., 0.035, 0.055, 0.005, 0., -0.004, 0.062, 0.005, 0., -0.008, 0.020, 0.005, 0., 0.020, 0.008,
                    0.004]);
                Gear::gem(&s, &g, 0.020, 0.058, 0.02, 0.015);
                if t.gem.get() > 0 { Gear::gem(&s, &g, -0.020, 0.058, 0.02, 0.015); }
            }
            items::Type::RIFLE => {
                my = 0.058;
                mz = 0.95;
                s.paint(dm, dc).plate(0.026, 0.22, &arr![0.10, 0.060, -0.14, 0.055, -0.38, 0.010, -0.40, -0.100, -0.36, -0.110, -0.16, -0.020, 0.02, 0.005,
                    0.56, 0.020, 0.58, 0.050]);
                s.paint(hm, hc).at(0., 0.058, 0.).lathe(10, 1., 1., &arr![0.05, 0., 0.05, 0.024, 0.18, 0.024, 0.20, 0.018, 0.84, 0.015, 0.86, 0.022, 0.94,
                    0.023, 0.94, 0.010, 0.92, 0.009]).at(0., 0., 0.).paint(Sculpt::METAL, trim).box_(0., 0.058, 0.11, 0.027, 0.026, 0.075).box_(0., 0.040,
                    0.54, 0.024, 0.026, 0.012).box_(0., 0.040, 0.72, 0.021, 0.022, 0.010).lathe(8, 1., 1., &arr![0., 0.001, 0.001, 0.001]).bar(6, &arr![0.,
                    0.005, 0.06, 0.005, 0., -0.045, 0.055, 0.005, 0., -0.048, 0., 0.005, 0., -0.005, -0.03, 0.005]);
                s.paint(hm, Gear::dark(hc, 0.55)).at(0., 0.108, 0.).lathe(10, 1., 1., &arr![-0.02, 0., -0.02, 0.022, 0.02, 0.017, 0.14, 0.017, 0.18, 0.024,
                    0.18, 0.]).at(0., 0., 0.);
                s.paint(Sculpt::GLOW, if t.gem.get() > 0 { g.color } else { 0x6ae0ff }).glow(0.8).at(0., 0.108, 0.).lathe(10, 1., 1., &arr![0.182, 0.019,
                    0.183, 0.]).at(0., 0., 0.);
                Gear::gem(&s, &g, 0.028, 0.058, 0.11, 0.017);
                if t.gem.get() > 0 { Gear::gem(&s, &g, -0.028, 0.058, 0.11, 0.017); }
                if h.tier >= 4 {
                    s.paint(hm, Gear::dark(hc, 0.5)).plate(0.016, 0.2, &arr![0.16, 0.010, 0.09, 0.010, 0.07, -0.12, 0.12, -0.135, 0.18, -0.115]);
                }
            }
            _ => {
                my = 0.058;
                mz = 0.78;
                s.paint(dm, dc).plate(0.028, 0.22, &arr![0.10, 0.055, -0.12, 0.055, -0.34, 0.010, -0.36, -0.095, -0.32, -0.105, -0.14, -0.020, 0.02, 0.]);
                s.paint(hm, hc).at(0.019, 0.060, 0.).lathe(10, 1., 1., &arr![0.06, 0., 0.06, 0.023, 0.72, 0.019, 0.74, 0.024, 0.78, 0.024, 0.78, 0.014, 0.70,
                    0.013]).at(-0.019, 0.060, 0.).lathe(10, 1., 1., &arr![0.06, 0., 0.06, 0.023, 0.72, 0.019, 0.74, 0.024, 0.78, 0.024, 0.78, 0.014, 0.70,
                    0.013]).at(0., 0., 0.);
                s.paint(dm, dc).box_(0., 0.022, 0.36, 0.034, 0.024, 0.085);
                s.paint(Sculpt::METAL, trim).box_(0., 0.050, 0.07, 0.040, 0.034, 0.055).box_(0., 0.060, 0.60, 0.044, 0.010, 0.012).bar(6, &arr![0., 0.005,
                    0.04, 0.005, 0., -0.045, 0.035, 0.005, 0., -0.048, -0.015, 0.005, 0., -0.005, -0.04, 0.005]);
                Gear::gem(&s, &g, 0.041, 0.050, 0.07, 0.020);
                if t.gem.get() > 0 { Gear::gem(&s, &g, -0.041, 0.050, 0.07, 0.020); }
            }
        }
        Gear::adorn(&s, t, rar, trim, wrap, picture);
        let f: Fun<dyn Fn(&Arr<f64>)> = if picture { Gear::stocky(t.type_.get()) } else { Default::default() };
        if !f.is_null() {
            s.warp(&{
                let f = f.clone();
                fun!(move |a0: &Arr<f64>| { (f)(a0); })
            });
        }
        let l: Ref<Look> = Gear::finish(&s);
        l.pair.set(t.type_.get() == items::Type::DAGGERS);
        l.muzzle_y.set(my);
        l.muzzle_z.set(mz);
        l
    }
    /// Colour of the light inside a precious weapon: its gem, else the nature of its metal, else its rarity.
    pub fn shine(t: &Ref<items::Tool>) -> i32 {
        if t.gem.get() > 0 { return Items::st().GEMS[t.gem.get()].color; }
        match Items::st().HEADS[t.head.get()].trait_ {
            materials::Trait::EMBER => { 0xff7a2a }
            materials::Trait::FROST => { 0x9ae0ff }
            materials::Trait::MOON => { 0xc8a8ff }
            materials::Trait::LIGHT => { 0xa8ffdc }
            materials::Trait::HEAVY => { 0x8a6aff }
            materials::Trait::MENDS => { 0x9ae060 }
            materials::Trait::SHATTERS => { 0xb060ff }
            materials::Trait::SHADE => { 0x8a6aff }
            materials::Trait::WINTER => { 0x9ae8ff }
            materials::Trait::CINDER => { 0xff8a30 }
            _ => { t.rarity.get().color.get() }
        }
    }
    /// What rarity adds to a weapon: nothing for common ones, then bands, a line of light, runes and wings, and for legendary ones glowing edges, crowns and
    /// halos.
    pub fn adorn(s: &Ref<Shape>, t: &Ref<items::Tool>, rar: i32, trim: i32, wrap: i32, picture: bool) {
        if rar == 0 { return; }
        let g: i32 = Gear::shine(t);
        let pale: i32 = 0xffffff & (g | 0x404040);
        let mut z0: f64 = Default::default();
        let mut z1: f64 = Default::default();
        let mut w: f64 = Default::default();
        let mut th: f64 = Default::default();
        let mut pom: f64 = Default::default();
        match t.type_.get() {
            items::Type::SWORD => {
                z0 = 0.115;
                z1 = 1.;
                w = 0.040;
                th = 0.0125;
                pom = -0.145;
            }
            items::Type::RAPIER => {
                z0 = 0.12;
                z1 = 1.12;
                w = 0.015;
                th = 0.0075;
                pom = -0.135;
            }
            items::Type::GREATSWORD => {
                z0 = 0.12;
                z1 = 1.58;
                w = 0.060;
                th = 0.018;
                pom = -0.40;
            }
            items::Type::DAGGERS => {
                z0 = 0.08;
                z1 = 0.48;
                w = 0.028;
                th = 0.0095;
                pom = -0.115;
            }
            items::Type::SPEAR => {
                z0 = 1.31;
                z1 = 1.69;
                w = 0.055;
                th = 0.012;
                pom = -0.62;
            }
            _ => {
                z0 = {
                    z1 = {
                        w = {
                            th = { pom = 0.; pom }; th
                        }; w
                    }; z1
                };
            }
        }
        if w > 0. {
            let L: f64 = z1 - z0;
            s.paint(Sculpt::METAL, trim).lathe(10, 1., 1., &arr![z0 - 0.035, 0., z0 - 0.034, 0.024, z0 - 0.010, 0.026, z0 - 0.004, 0.012]);
            if rar >= 2 {
                s.paint(Sculpt::GLOW, g).glow(0.55).blade(&arr![z0 + L * 0.03, -w * 0.13, w * 0.13, th * 1.12, z0 + L * 0.55, -w * 0.10, w * 0.10, th * 1.02,
                    z0 + L * 0.72, -0.001, 0.001, th * 0.5]);
                s.paint(Sculpt::GLOW, g).glow(0.5).gem(0., 0., pom, 0.013 + w * 0.12);
            }
            if rar >= 3 {
                for k in 0..4 {
                    for e in (-1..=1).step_by(2) {
                        s.paint(Sculpt::GLOW, pale).glow(0.8).gem(e as f64 * th * 0.95, 0., z0 + L * (0.12 + k as f64 * 0.13), w * 0.21);
                    }
                }
                for e in (-1..=1).step_by(2) {
                    let b: f64 = if t.type_.get() == items::Type::SPEAR { 0.02 } else { w + 0.035 };
                    s.paint(Sculpt::METAL, trim).bar(6, &arr![0., e as f64 * b, z0 - 0.03, 0.013, 0., e as f64 * (b + 0.055), z0 + 0.015, 0.010, 0.,
                        e as f64 * (b + 0.085), z0 + 0.10, 0.002]).bar(6, &arr![0., e as f64 * b * 0.9, z0 - 0.03, 0.010, 0., e as f64 * (b + 0.035),
                        z0 - 0.06, 0.008, 0., e as f64 * (b + 0.075), z0 - 0.11, 0.002]);
                }
            }
            if rar >= 4 {
                for e in (-1..=1).step_by(2) {
                    let b: f64 = w + 0.02;
                    s.paint(Sculpt::METAL, 0xf2c24e).bar(6, &arr![0., e as f64 * b, z0 - 0.01, 0.014, 0., e as f64 * (b + 0.075), z0 + 0.06, 0.011, 0.,
                        e as f64 * (b + 0.10), z0 + 0.20, 0.002]).bar(6, &arr![0., e as f64 * b, z0, 0.011, 0., e as f64 * (b + 0.045), z0 + 0.09, 0.008, 0.,
                        e as f64 * (b + 0.05), z0 + 0.27, 0.001]);
                    s.paint(Sculpt::GLOW, g).glow(1.).bar(4, &arr![0., e as f64 * w * 1.04, z0 + 0.03, 0.0045, 0., e as f64 * w * 0.98, z0 + L * 0.55, 0.0045,
                        0., e as f64 * w * 0.52, z0 + L * 0.90, 0.003, 0., 0., z1 + 0.015, 0.001]);
                }
                s.paint(Sculpt::GLOW, pale).glow(1.).gem(0., 0., z0 - 0.02, 0.030 + w * 0.15).gem(0., 0., z1 + 0.055, 0.012);
                s.paint(Sculpt::CLOTH, wrap).bar(5, &arr![0., -0.01, pom + 0.01, 0.010, 0.01, -0.06, pom - 0.06, 0.009, 0.03, -0.13, pom - 0.10, 0.002]);
            }
            return;
        }
        if t.type_.get().gun() {
            let end: f64 = if t.type_.get() == items::Type::PISTOL { 0.30 } else if t.type_.get() == items::Type::RIFLE { 0.90 } else { 0.74 };
            let mid: f64 = end * 0.55;
            let y: f64 = 0.060;
            let rr: f64 = if t.type_.get() == items::Type::SCATTER { 0.046 } else { 0.025 };
            s.at(0., y, 0.).paint(Sculpt::METAL, trim).lathe(10, 1., if t.type_.get() == items::Type::SCATTER { 0.62 } else { 1. }, &arr![mid - 0.012, 0.,
                mid - 0.012, rr, mid + 0.012, rr, mid + 0.012, 0.]).at(0., 0., 0.);
            if rar >= 2 {
                s.paint(Sculpt::GLOW, g).glow(0.7).bar(4, &arr![0., y + rr * 0.92, 0.10, 0.0045, 0., y + rr * 0.85, end - 0.03, 0.0035]);
            }
            if rar >= 3 {
                for e in (-1..=1).step_by(2) {
                    s.paint(Sculpt::METAL, trim).bar(5, &arr![e as f64 * 0.026, y - 0.015, 0.05, 0.006, e as f64 * 0.034, y - 0.005, 0.15, 0.007,
                        e as f64 * 0.026, y + 0.012, 0.27 * min(1., end), 0.002]);
                    s.paint(Sculpt::GLOW, pale).glow(0.8).gem(e as f64 * 0.031, y - 0.008, 0.10, 0.011);
                    s.paint(Sculpt::METAL, trim).bar(5, &arr![0., y + rr, end - 0.05, 0.008, e as f64 * 0.02, y + rr + 0.035, end - 0.08, 0.002]);
                }
            }
            if rar >= 4 {
                for k in 0..3 {
                    let z: f64 = end + 0.012 + k as f64 * 0.035;
                    let q: f64 = rr * (1.35 - k as f64 * 0.16);
                    Gear::halo(s, 0., y, z, q, 0.0035, g, 10);
                }
                s.paint(Sculpt::GLOW, pale).glow(1.).gem(0., y + rr + 0.022, 0.02, 0.016);
                s.paint(Sculpt::CLOTH, wrap).bar(5, &arr![0., -0.05, -0.04, 0.010, 0.02, -0.12, -0.09, 0.009, 0.03, -0.20, -0.10, 0.002]);
            }
            return;
        }
        let mut hz: f64 = Default::default();
        let mut hr: f64 = Default::default();
        let mut tip: f64 = Default::default();
        let sideways: bool = false;
        match t.type_.get() {
            items::Type::AXE => {
                hz = 0.60;
                hr = 0.15;
                tip = 0.76;
            }
            items::Type::PICK => {
                hz = 0.62;
                hr = 0.11;
                tip = 0.70;
            }
            items::Type::SHOVEL => {
                hz = 0.66;
                hr = 0.10;
                tip = 0.66;
            }
            items::Type::HAMMER => {
                hz = 0.90;
                hr = 0.24;
                tip = 1.06;
            }
            items::Type::GREATAXE => {
                hz = 0.96;
                hr = 0.20;
                tip = 1.25;
            }
            items::Type::MACE => {
                hz = 0.69;
                hr = 0.17;
                tip = 0.87;
            }
            items::Type::STAFF => {
                hz = 1.10;
                hr = 0.15;
                tip = 1.16;
            }
            _ => {
                hz = 1.10;
                hr = 0.15;
                tip = 1.18;
            }
        }
        let nk: f64 = hz - (if t.type_.get() == items::Type::HAMMER { 0.13 } else if t.type_.get() == items::Type::GREATAXE { 0.24 } else if t.type_.get() == items::Type::STAFF { 0.28 } else { 0.16 });
        {
            let mut k: i32 = 0;
            while k < min(3, rar) {
                s.paint(Sculpt::METAL, trim).lathe(10, 1., 1., &arr![nk - k as f64 * 0.05 - 0.012, 0., nk - k as f64 * 0.05 - 0.012, 0.026,
                    nk - k as f64 * 0.05 + 0.012, 0.026, nk - k as f64 * 0.05 + 0.012, 0.]);
                k += 1;
            }
        }
        if rar >= 2 {
            s.paint(Sculpt::GLOW, g).glow(0.7).lathe(10, 1., 1., &arr![nk - 0.034, 0., nk - 0.034, 0.0235, nk - 0.016, 0.0235, nk - 0.016, 0.]);
            s.paint(Sculpt::GLOW, g).glow(0.6).gem(0., 0., -0.14 - (if hz > 0.85 { 0.30 } else { 0. }), 0.020);
        }
        if rar >= 3 {
            for e in (-1..=1).step_by(2) {
                s.paint(Sculpt::METAL, trim).bar(6, &arr![0., e as f64 * 0.02, nk + 0.02, 0.012, 0., e as f64 * 0.075, nk + 0.05, 0.009, 0., e as f64 * 0.10,
                    nk + 0.13, 0.002]).bar(6, &arr![e as f64 * 0.02, 0., nk + 0.02, 0.010, e as f64 * 0.055, 0., nk + 0.05, 0.007, e as f64 * 0.065, 0., nk
                    + 0.12, 0.002]);
                for k in 0..3 {
                    s.paint(Sculpt::GLOW, pale).glow(0.8).gem(e as f64 * 0.019, 0., nk - 0.19 - k as f64 * 0.07, 0.010);
                }
            }
            s.paint(Sculpt::CLOTH, wrap).bar(5, &arr![0., 0.02, nk - 0.12, 0.012, 0.02, 0.08, nk - 0.20, 0.011, 0.01, 0.17, nk - 0.25, 0.003]);
        }
        if rar >= 4 {
            // in a picture the halo stands behind the head, where it can be seen
            if picture {
                let R: f64 = hr + 0.05;
                s.paint(Sculpt::GLOW, g).glow(1.);
                for k in 0..24 {
                    let a: f64 = k as f64 * 0.2618;
                    let b: f64 = a + 0.2618;
                    if t.type_.get() == items::Type::SHOVEL {
                        s.bar(4, &arr![a.cos() * R, -0.05, hz + a.sin() * R, 0.008, b.cos() * R, -0.05, hz + b.sin() * R, 0.008]);
                    } else {
                        s.bar(4, &arr![-0.05, a.cos() * R, hz + a.sin() * R, 0.008, -0.05, b.cos() * R, hz + b.sin() * R, 0.008]);
                    }
                }
            } else {
                Gear::halo(s, 0., 0., hz, hr + 0.075, 0.0055, g, 22);
                for k in 0..4 {
                    let a: f64 = k as f64 * PI / 2. + 0.785;
                    let x: f64 = a.cos() * (hr + 0.075);
                    let y: f64 = a.sin() * (hr + 0.075);
                    s.paint(Sculpt::GLOW, pale).glow(1.).gem(x, y, hz, 0.020);
                }
            }
            s.paint(Sculpt::METAL, 0xf2c24e).lathe(8, 1., 1., &arr![tip - 0.02, 0.030, tip + 0.01, 0.022, tip + 0.09, 0.001]);
            s.paint(Sculpt::GLOW, pale).glow(1.).gem(0., 0., tip + 0.12, 0.015);
            s.paint(Sculpt::CLOTH, wrap).bar(5, &arr![0., -0.02, nk - 0.12, 0.012, -0.02, -0.09, nk - 0.21, 0.011, -0.01, -0.20, nk - 0.28, 0.003]);
        }
    }
    pub fn halo(s: &Ref<Shape>, x: f64, y: f64, z: f64, r: f64, w: f64, c: i32, n: i32) {
        s.paint(Sculpt::GLOW, c).glow(1.);
        for k in 0..n {
            let a: f64 = k as f64 * 6.2832 / n as f64;
            let b: f64 = (k + 1) as f64 * 6.2832 / n as f64;
            s.bar(4, &arr![x + a.cos() * r, y + a.sin() * r, z, w, x + b.cos() * r, y + b.sin() * r, z, w]);
        }
    }
    /// A spell book: cloth and a plain clasp for common spells, up to gold corners, a glowing seal and floating runes.
    pub fn book(s: &Ref<Shape>, q: Spell) {
        let rar: i32 = q.rarity.get().ordinal();
        let trim: i32 = Gear::st().TRIM[rar];
        let c: i32 = arr![0x7a5a3e, 0x3f7a52, 0x2c4f9c, 0x6a35a0, 0x9c2a22][rar];
        s.paint(Sculpt::LEATHER, c).box_(0., 0.055, 0., 0.20, 0.012, 0.27).box_(0., -0.055, 0., 0.20, 0.012, 0.27).box_(-0.20, 0., 0., 0.014, 0.066,
            0.27).paint(Sculpt::CLOTH, 0xf0e4c4).box_(0.006, 0., 0., 0.185, 0.044, 0.255);
        s.paint(Sculpt::LEATHER, Gear::dark(c, 0.7));
        for k in -1..=1 { s.box_(-0.21, 0., k as f64 * 0.16, 0.010, 0.058, 0.022); }
        if rar >= 1 { s.paint(Sculpt::METAL, trim).box_(0.19, 0., 0., 0.022, 0.062, 0.035); }
        for f in (-1..=1).step_by(2) {
            let y: f64 = f as f64 * 0.068;
            let r: f64 = 0.058 + rar as f64 * 0.008;
            s.paint(Sculpt::METAL, trim);
            if rar > 0 {
                for k in 0..12 {
                    let a: f64 = k as f64 * 0.5236;
                    let b: f64 = a + 0.5236;
                    s.bar(4, &arr![a.cos() * r, y, a.sin() * r, 0.008, b.cos() * r, y, b.sin() * r, 0.008]);
                }
            }
            s.paint(Sculpt::GLOW, q.color.get()).glow(0.3 + rar as f64 * 0.17);
            for k in 0..3 + rar {
                let n: f64 = (3 + rar) as f64;
                let a: f64 = k as f64 * 6.2832 / n + 1.571;
                let b: f64 = a + 6.2832 / n * (if rar == 0 { 1 } else { 2 }) as f64;
                s.bar(4, &arr![a.cos() * r * 0.92, y, a.sin() * r * 0.92, 0.009, b.cos() * r * 0.92, y, b.sin() * r * 0.92, 0.009]);
            }
            s.gem(0., y, 0., 0.020 + rar as f64 * 0.004);
            if rar >= 2 {
                for a in (-1..=1).step_by(2) {
                    for b in (-1..=1).step_by(2) {
                        s.paint(Sculpt::METAL, trim).box_(a as f64 * 0.165, f as f64 * 0.060, b as f64 * 0.235, 0.038, 0.012, 0.038);
                    }
                }
            }
            if rar >= 3 {
                for k in 0..8 {
                    let a: f64 = k as f64 * 0.7854;
                    s.paint(Sculpt::METAL, trim).bar(4, &arr![a.cos() * 0.10, y, a.sin() * 0.10, 0.006, a.cos() * 0.135, y, a.sin() * 0.16, 0.002]);
                    s.paint(Sculpt::GLOW, q.color.get()).glow(0.8).gem(a.cos() * 0.15, y, a.sin() * 0.185, 0.010);
                }
            }
            if rar >= 4 {
                s.paint(Sculpt::GLOW, q.color.get()).glow(1.).gem(0., f as f64 * 0.15, 0., 0.042);
                for k in 0..6 {
                    let a: f64 = k as f64 * 1.0472;
                    s.gem(a.cos() * 0.25, f as f64 * 0.09, a.sin() * 0.25, 0.015);
                }
            }
        }
        s.z_up();
    }
    pub fn grip(s: &Ref<Shape>, a: f64, b: f64, r: f64, dm: i32, dc: i32, wrap: i32, trim: i32) {
        s.paint(dm, dc).lathe(8, 0.85, 1., &arr![a, 0., a, r, b, r * 1.05, b, 0.]).paint(Sculpt::LEATHER, wrap);
        {
            let mut z: f64 = a + 0.02;
            while z < b - 0.015 {
                s.lathe(8, 0.85, 1., &arr![z, r * 1.02, z + 0.010, r * 1.22, z + 0.020, r * 1.02]);
                z += 0.026;
            }
        }
        s.paint(Sculpt::METAL, trim).lathe(8, 1., 1., &arr![a - 0.035, 0., a - 0.030, r * 1.2, a - 0.012, r * 1.65, a + 0.004, r * 1.15]);
    }
    pub fn haft(s: &Ref<Shape>, a: f64, b: f64, r: f64, dm: i32, dc: i32, wrap: i32) {
        s.paint(dm, dc).lathe(8, 0.85, 1., &arr![a, 0., a, r * 1.15, a + 0.03, r, (a + b) / 2., r * 1.08, b, r, b, 0.]).paint(Sculpt::LEATHER, wrap);
        {
            let mut z: f64 = -0.07;
            while z < 0.07 {
                s.lathe(8, 0.85, 1., &arr![z, r * 1.06, z + 0.012, r * 1.24, z + 0.024, r * 1.06]);
                z += 0.028;
            }
        }
        if b > 0.9 {
            {
                let mut z: f64 = 0.28;
                while z < 0.42 {
                    s.lathe(8, 0.85, 1., &arr![z, r * 1.06, z + 0.012, r * 1.24, z + 0.024, r * 1.06]);
                    z += 0.028;
                }
            }
        }
    }
    pub fn gem(s: &Ref<Shape>, g: &Ref<items::Gem>, x: f64, y: f64, z: f64, r: f64) {
        if g.item == 0 { return; }
        s.paint(Sculpt::GLOW, g.color).glow(0.55).gem(x, y, z, r);
    }
    // ---- blocks and materials
    /// A block the way the hero has chosen to shape it, for the hand.
    pub fn form(&self, id: i32, shape: i32) -> Ref<Look> {
        self.made.compute_if_absent(cat!("form", id, "/", shape), |k: &Str| {
            let l: Ref<Look> = self.shaped(Build::voxel_7(id, shape, 0, 0.9, false, &arr![0.8, 0.3, 0.2], &Arr::NULL));
            l.size.set(1.);
            return l.clone();
        })
    }
    /// A block in one of the shapes of Shapes, for pictures.
    pub fn shaped(&self, v: i32) -> Ref<Look> {
        let id: i32 = Blocks::what(v);
        let s: i32 = Blocks::shape(v);
        let f: Arr<i32> = Blocks::st().FACE[id].clone();
        let o: Ref<Shape> = Shape::new();
        let top: i32 = if id == Blocks::GRASS { Blocks::X_TURF_TOP } else { f[0] };
        let side: i32 = if id == Blocks::GRASS { Blocks::X_TURF_SIDE } else { f[1] };
        let lay: Arr<i32> = arr![top, side, f[2]];
        if s >= Blocks::S_SLOPE_TOP && s < Blocks::S_END {
            for a in Shapes::st().FACES[s].slice() {
                o.texture(lay[a.lay], f[3]).glow(Blocks::st().GLOW[id] as f64);
                if id == Blocks::GLASS { o.cut(); }
                let p: Arr<Arr<f64>> = a.p.clone();
                let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
                for i in 0..4 {
                    let c: Arr<f64> = p[min(i, p.len() - 1)].clone();
                    q.set(i, arr![c[0] - 0.5, c[1] - 0.5, c[2] - 0.5]);
                }
                o.piece(&q, &a.t);
            }
        } else {
            let b: Arr<Arr<f32>> = if s >= Blocks::S_SLOPE && s < Blocks::S_SLOPE + 4 || s >= Blocks::S_CORNER
                && s < Blocks::S_COUNT { Arr::NULL } else { Blocks::boxes(v) };
            if b.is_null() { Gear::roof(&o, s, &lay, f[3]); } else {
                for c in b.slice() {
                    for k in 0..6 {
                        let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
                        let t: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
                        for i in 0..4 {
                            let u: f64 = (if i == 1 || i == 2 { 1 } else { 0 }) as f64;
                            let w: f64 = (if i > 1 { 1 } else { 0 }) as f64;
                            let e: Arr<f64> = if k == 0 { arr![1., w, 1. - u] } else if k == 1 { arr![0., w, u] } else if k == 2 { arr![u, 1.,
                                1. - w] } else if k == 3 { arr![u, 0., w] } else if k == 4 { arr![u, w, 1.] } else { arr![1. - u, w, 0.] };
                            for j in 0..3 { e.set(j, c[j] as f64 + (c[j + 3] - c[j]) as f64 * e[j]); }
                            t.set(i, if k < 2 { arr![if k == 0 { 1. - e[2] } else { e[2] }, 1. - e[1]] } else if k < 4 { arr![e[0],
                                if k == 2 { e[2] } else { 1. - e[2] }] } else { arr![if k == 4 { e[0] } else { 1. - e[0] }, 1. - e[1]] });
                            q.set(i, arr![e[0] - 0.5, e[1] - 0.5, e[2] - 0.5]);
                        }
                        o.texture(lay[if k == 2 { 0 } else if k == 3 { 2 } else { 1 }], f[3]).glow(Blocks::st().GLOW[id] as f64);
                        if id == Blocks::GLASS { o.cut(); }
                        o.piece(&q, &t);
                    }
                }
            }
        }
        Gear::finish(&o)
    }
    /// Slopes, hips and valleys as one skin over their corners.
    pub fn roof(o: &Ref<Shape>, s: i32, lay: &Arr<i32>, tint: i32) {
        let h: Arr<Arr<f64>> = grid![f64; 2, 2];
        for x in 0..2 {
            for z in 0..2 {
                let d: i32 = if s < Blocks::S_CORNER { s - Blocks::S_SLOPE } else { s - Blocks::S_CORNER & 3 };
                let px: bool = d == 0 || d == 3;
                let pz: bool = d < 2;
                h[x].set(z, (if s < Blocks::S_CORNER { if d == 0 { x } else if d == 1 { 1 - x } else if d == 2 { z } else { 1 - z } } else if s < Blocks::S_VALLEY { if (x == 1) == px && (z == 1) == pz { 1 } else { 0 } } else if (x == 1) != px && (z == 1) != pz { 0 } else { 1 }) as f64);
            }
        }
        let c: Arr<Arr<f64>> = arr![arr![0., h[0][1], 1.], arr![1., h[1][1], 1.], arr![1., h[1][0], 0.], arr![0., h[0][0], 0.]];
        let odd: bool = s >= Blocks::S_CORNER && s - Blocks::S_CORNER & 1 == 0;
        // the fold runs through the special corner
        let t: Arr<Arr<i32>> = if s < Blocks::S_CORNER { arr![arr![0, 1, 2, 3]] } else if odd { arr![arr![1, 2, 3, 3], arr![3, 0, 1, 1]] } else { arr![arr![0,
            1, 2, 2], arr![2, 3, 0, 0]] };
        o.texture(lay[0], tint);
        for q in t.slice() { Gear::skin(o, &arr![c[q[0]].clone(), c[q[1]].clone(), c[q[2]].clone(), c[q[3]].clone()]); }
        o.texture(lay[1], tint);
        for i in 0..4 {
            let a: Arr<f64> = c[i].clone();
            let b: Arr<f64> = c[(i + 1) % 4].clone();
            if a[1] + b[1] < 0.01 { continue; }
            let A: Arr<f64> = arr![a[0], 0., a[2]];
            let B: Arr<f64> = arr![b[0], 0., b[2]];
            if a[1] < 0.01 { Gear::skin(o, &arr![A.clone(), B.clone(), b.clone(), b.clone()]); } else if b[1] < 0.01 { Gear::skin(o, &arr![A.clone(),
                B.clone(), a.clone(), a.clone()]); } else { Gear::skin(o, &arr![A.clone(), B.clone(), b.clone(), a.clone()]); }
        }
    }
    pub fn skin(o: &Ref<Shape>, p: &Arr<Arr<f64>>) {
        let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
        let t: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
        let flat: bool = p[0][0] != p[2][0] && p[0][2] != p[2][2] && (p[0][0] - p[1][0]).abs() + (p[0][2] - p[1][2]).abs() > 0. && !(p[0][1] == 0.
            && p[1][1] == 0. && p[2][0] == p[1][0] && p[2][2] == p[1][2]);
        for i in 0..4 {
            q.set(i, arr![p[i][0] - 0.5, p[i][1] - 0.5, p[i][2] - 0.5]);
            t.set(i, if flat { arr![p[i][0], p[i][2]] } else { arr![if p[0][0] == p[1][0] { p[i][2] } else { p[i][0] }, 1. - p[i][1]] });
        }
        o.piece(&q, &t);
    }
    pub fn block(id: i32) -> Ref<Look> {
        let s: Ref<Shape> = Shape::new();
        let k: i32 = Blocks::st().KIND[id] as i32;
        if id == Blocks::TORCH {
            s.paint(Sculpt::WOOD, 0x7a5638).box_(0., 0., 0., 0.04, 0.24, 0.04).paint(Sculpt::GLOW, 0xffb048).glow(1.).box_(0., 0.29, 0., 0.055, 0.06, 0.055);
            return Gear::finish(&s);
        }
        if id == Blocks::LANTERN {
            s.paint(Sculpt::METAL, 0x4a4650).box_(0., 0.19, 0., 0.15, 0.025, 0.15).box_(0., -0.19, 0., 0.15, 0.025, 0.15).box_(0.13, 0., 0.13, 0.018, 0.18,
                0.018).box_(-0.13, 0., 0.13, 0.018, 0.18, 0.018).box_(0.13, 0., -0.13, 0.018, 0.18, 0.018).box_(-0.13, 0., -0.13, 0.018, 0.18,
                0.018).paint(Sculpt::GLOW, 0xffc860).glow(1.).box_(0., 0., 0., 0.10, 0.16, 0.10);
            return Gear::finish(&s);
        }
        if id == Blocks::DOOR || id == Blocks::LADDER {
            let x: Arr<i32> = if id == Blocks::DOOR { arr![Blocks::X_DOOR_LO, Blocks::X_DOOR_HI] } else { arr![Blocks::X_LADDER] };
            for i in 0..x.len() {
                let y: f64 = if id == Blocks::DOOR { i as f64 * 0.8 - 0.8 } else { -0.4 };
                let w: f64 = 0.4;
                s.texture(x[i], 0xffffff);
                if id == Blocks::LADDER { s.cut(); }
                s.face(&arr![-w, y, 0.03], &arr![w, y, 0.03], &arr![w, y + 0.8, 0.03], &arr![-w, y + 0.8, 0.03]);
                s.face(&arr![w, y, -0.03], &arr![-w, y, -0.03], &arr![-w, y + 0.8, -0.03], &arr![w, y + 0.8, -0.03]);
            }
            return Gear::finish(&s);
        }
        if k == Blocks::K_PLANT as i32 || k == Blocks::K_LEAF as i32 {
            let x: i32 = match id {
                Blocks::FL_RED => { Blocks::X_FL_RED }
                Blocks::FL_YELLOW => { Blocks::X_FL_YELLOW }
                Blocks::FL_BLUE => { Blocks::X_FL_BLUE }
                Blocks::FL_WHITE => { Blocks::X_FL_WHITE }
                Blocks::REED => { Blocks::X_REED }
                Blocks::FERN => { Blocks::X_FERN }
                Blocks::SAPLING => { Blocks::X_SAPLING }
                Blocks::LILY => { Blocks::X_LILY }
                Blocks::MOONBLOOM => { Blocks::X_MOONBLOOM }
                Blocks::HEATHER => { Blocks::X_HEATHER }
                waterbeds::SPRAY_FERN..=waterbeds::CASCADE_MOSS if Textures::st().beds.get() > 0 => { labpbr::PLANTS as i32 + id - 49 }
                _ => { 0 }
            };
            if Props::crop(id) {
                Gear::crop(&s, id);
                return Gear::finish(&s);
            }
            if id == Blocks::GLOWCAP {
                s.paint(Sculpt::SKIN, 0xd8e8e0).lathe(8, 1., 1., &arr![0., 0.05, 0.22, 0.04]).paint(Sculpt::GLOW, 0x7ae8ff).glow(0.7).lathe(12, 1., 1.,
                    &arr![0.18, 0., 0.18, 0.18, 0.24, 0.17, 0.32, 0.10, 0.35, 0.]);
                return Gear::finish(&Gear::turn_up(&s));
            }
            if id == Blocks::GLOWFRUIT {
                s.paint(Sculpt::GLOW, 0xffc050).glow(0.8).lathe(12, 1., 1., &arr![-0.2, 0., -0.16, 0.13, 0., 0.19, 0.14, 0.12, 0.2, 0.]);
                return Gear::finish(&Gear::turn_up(&s));
            }
            Gear::cutout(&s, x, if id == Blocks::FERN { 0x6f9c3e } else { 0xffffff });
            return Gear::finish(&s);
        }
        if id == Blocks::BENCH || Props::is(id) {
            Gear::furnishing(&s, id);
            return Gear::finish(&s);
        }
        let f: Arr<i32> = Blocks::st().FACE[id].clone();
        let mut side: i32 = f[1];
        let mut top: i32 = f[0];
        let bot: i32 = f[2];
        let tint: i32 = f[3];
        if id == Blocks::GRASS {
            top = Blocks::X_TURF_TOP;
            side = Blocks::X_TURF_SIDE;
        }
        let h: f64 = if id == Blocks::BED { 0.28 } else if id == Blocks::CHEST { 0.44 } else { 0.5 };
        let w: f64 = if id == Blocks::CHEST { 0.46 } else { 0.5 };
        let a: f64 = -w;
        let b: f64 = w;
        let c: f64 = -0.5;
        let e: f64 = c + h * 2.;
        let z0: f64 = -w;
        let z1: f64 = w;
        let gl: f64 = Blocks::st().GLOW[id] as f64;
        s.texture(side, tint).glow(gl);
        if id == Blocks::GLASS {
            Gear::cube(&s, a, c, z0, b, e, z1);
            s.texture(Blocks::X_GLASS, 0xffffff);
            return Gear::cut_cube();
        }
        s.face(&arr![b, c, z1], &arr![b, c, z0], &arr![b, e, z0], &arr![b, e, z1]).face(&arr![a, c, z0], &arr![a, c, z1], &arr![a, e, z1], &arr![a, e,
            z0]).face(&arr![a, c, z1], &arr![b, c, z1], &arr![b, e, z1], &arr![a, e, z1]).face(&arr![b, c, z0], &arr![a, c, z0], &arr![a, e, z0], &arr![b, e,
            z0]);
        s.texture(top, tint).glow(gl).face(&arr![a, e, z1], &arr![b, e, z1], &arr![b, e, z0], &arr![a, e, z0]);
        s.texture(bot, tint).glow(gl).face(&arr![a, c, z0], &arr![b, c, z0], &arr![b, c, z1], &arr![a, c, z1]);
        Gear::finish(&s)
    }
    /// How much smaller a piece of furniture is as an item.
    pub fn shrink(v: i32) -> f64 {
        let mut lo: f64 = 0.;
        let mut hi: f64 = 1.;
        for a in Props::of(v).parts.look() {
            if a.kind == Props::BOX {
                hi = max(hi, a.p[4]);
                lo = min(lo, min(a.p[0], a.p[2]));
            }
        }
        1. / max(hi, 1. - 2. * lo)
    }
    pub fn furnishing(s: &Ref<Shape>, v: i32) {
        let k: f64 = Gear::shrink(v);
        for a in Props::of(v).parts.look() {
            let p: Arr<f64> = a.p.clone();
            if a.tex > 0 { s.texture(a.tex, Props::color(a, v)); } else { s.paint(if a.glow > 0.3 { Sculpt::GLOW } else { Sculpt::CLOTH }, Props::color(a,
                v)).glow(a.glow); }
            let X: f64 = (p[0] - 0.5) * k;
            let Y: f64 = p[1] * k - 0.5;
            let Z: f64 = (p[2] - 0.5) * k;
            match a.kind {
                Props::BOX => {
                    s.box_((X + (p[3] - 0.5) * k) / 2., (Y + p[4] * k - 0.5) / 2., (Z + (p[5] - 0.5) * k) / 2., (p[3] - p[0]) * k / 2., (p[4] - p[1]) * k / 2.,
                        (p[5] - p[2]) * k / 2.);
                }
                Props::ROD => {
                    let width: f64 = if v == Props::WEB { k * 2. } else { k };
                    s.bar(max(5, a.n), &arr![X, Y, Z, p[6] * width, (p[3] - 0.5) * k, p[4] * k - 0.5, (p[5] - 0.5) * k, p[7] * width]);
                }
                Props::BALL => { s.gem(X, Y + p[4] * k * 0.4, Z, (p[3] + p[4]) * 0.5 * k); }
                _ => {
                    let l: f64 = (p[3] * p[3] + p[4] * p[4] + p[5] * p[5]).sqrt() / p[6];
                    s.bar(5, &arr![X, Y, Z, p[7] * k, X + p[3] / l * k * 0.7, Y + p[4] / l * k * 0.7, Z + p[5] / l * k * 0.7, p[7] * k, X + p[3] / l * k, Y
                        + p[4] / l * k, Z + p[5] / l * k, 0.002]);
                }
            }
        }
    }
    pub fn web() -> Ref<Look> {
        let s: Ref<Shape> = Shape::new();
        for sign in arr![-1, 1].iter() {
            s.paint(Sculpt::CLOTH, 0xdadcd6);
            let x: Arr<f64> = arr![-0.50, -0.08, 0.50, 0.50, 0.50, 0.09, -0.50, -0.50, -0.50];
            let y: Arr<f64> = arr![0.50, 0.50, 0.50, 0.04, -0.50, -0.50, -0.50, 0.04, 0.50];
            for i in 0..8 {
                s.bar(4, &arr![0., 0.5, 0., 0.009, x[i], 0.5 + y[i], sign as f64 * x[i], 0.007]);
                for n in 1..6 {
                    let k: f64 = n as f64 * 0.157;
                    let a: f64 = x[i] * k;
                    let b: f64 = y[i] * k;
                    let c: f64 = x[i + 1] * k;
                    let d: f64 = y[i + 1] * k;
                    let e: f64 = (a + c) * 0.45;
                    s.bar(4, &arr![a, 0.5 + b, sign as f64 * a, 0.006, e, 0.5 + (b + d) * 0.45, sign as f64 * e, 0.004, c, 0.5 + d, sign as f64 * c, 0.006]);
                }
            }
        }
        let web: Ref<Look> = Gear::finish(&s);
        web.far.set(web.mesh.get());
        web
    }
    pub fn window() -> Ref<Look> {
        let s: Ref<Shape> = Shape::new();
        // Leave the lights empty so no depth-only triangle can obscure the view.
        s.paint(Sculpt::WOOD, 0x67452e);
        for a in arr![-0.469, 0., 0.469].iter() {
            let r: f64 = if a == 0. { 0.024 } else { 0.031 };
            s.box_(a, 0.50, 0., r, 0.50, 0.044);
            s.box_(0., 0.50 + a, 0., 0.50, r, 0.039);
        }
        s.paint(Sculpt::WOOD, 0xb38a4c);
        for y in arr![0.17, 0.83].iter() { s.box_(-0.47, y, 0., 0.032, 0.048, 0.052); }
        s.box_(0.46, 0.5, 0., 0.041, 0.022, 0.067);
        let w: Ref<Look> = Gear::finish(&s);
        w.far.set(w.mesh.get());
        w
    }
    pub fn carpet(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, w: f64, d: f64, dye: i32) {
        Pose::put(&self.m, 0, q, x, y, z, 0., 0., 0., w, 1., d);
        self.R.bodies.draw(l.mesh.peek(), &self.m, -1, 0, 0, dye, 0xffffff, 0., 0., 0., -1.);
    }
    pub fn cut_cube() -> Ref<Look> {
        let s: Ref<Shape> = Shape::new();
        s.texture(Blocks::X_GLASS, 0xffffff);
        s.cut();
        Gear::cube(&s, -0.5, -0.5, -0.5, 0.5, 0.5, 0.5);
        Gear::finish(&s)
    }
    pub fn cube(s: &Ref<Shape>, a: f64, c: f64, z0: f64, b: f64, e: f64, z1: f64) {
        s.box_((a + b) / 2., (c + e) / 2., (z0 + z1) / 2., (b - a) / 2., (e - c) / 2., (z1 - z0) / 2.);
    }
    pub fn crop(s: &Ref<Shape>, id: i32) {
        match id {
            Props::WHEAT => {
                for i in 0..7 {
                    let a: f64 = (i - 3) as f64 * 0.06;
                    s.paint(Sculpt::HAIR, 0xd0ac50).bar(4, &arr![a * 0.4, -0.45, 0., 0.010, a, 0.15, (i % 2) as f64 * 0.05, 0.010]).paint(Sculpt::HAIR,
                        0xf0c45c).bar(5, &arr![a, 0.12, (i % 2) as f64 * 0.05, 0.035, a * 1.3, 0.42, (i % 2) as f64 * 0.05, 0.008]);
                }
                s.paint(Sculpt::LEATHER, 0xa03a30).box_(0., -0.16, 0., 0.09, 0.03, 0.06);
            }
            Props::CABBAGE => {
                s.paint(Sculpt::SKIN, 0xa0ce6c).gem(0., 0., 0., 0.30);
                for i in 0..6 {
                    let a: f64 = i as f64 * 1.047;
                    s.paint(Sculpt::SKIN, if i % 2 == 0 { 0x76b054 } else { 0x88c060 }).gem(a.cos() * 0.20, -0.06, a.sin() * 0.20, 0.20);
                }
            }
            Props::PUMPKIN => {
                for i in 0..8 {
                    let a: f64 = i as f64 * 0.7854;
                    s.paint(Sculpt::SKIN, if i % 2 == 0 { 0xf0922c } else { 0xe07f22 }).gem(a.cos() * 0.17, -0.04, a.sin() * 0.17, 0.22);
                }
                s.paint(Sculpt::WOOD, 0x60803e).bar(6, &arr![0., 0.10, 0., 0.04, 0.05, 0.30, 0.02, 0.025]);
            }
            Props::CARROT => {
                s.paint(Sculpt::SKIN, 0xf0822a).bar(9, &arr![0., 0.10, 0., 0.11, 0., -0.12, 0., 0.075, 0.02, -0.44, 0., 0.004]).paint(Sculpt::HAIR,
                    0x5aa040).bar(4, &arr![0., 0.10, 0., 0.03, -0.13, 0.42, 0., 0.006]).bar(4, &arr![0., 0.10, 0., 0.03, 0.02, 0.46, 0.06, 0.006]).bar(4,
                    &arr![0., 0.10, 0., 0.03, 0.14, 0.40, -0.04, 0.006]);
            }
            _ => {
                for i in 0..10 {
                    let r: i32 = if i < 4 { 0 } else if i < 7 { 1 } else if i < 9 { 2 } else { 3 };
                    let k: i32 = if i < 4 { i } else if i < 7 { i - 4 } else if i < 9 { i - 7 } else { 0 };
                    s.paint(Sculpt::GLOSS, if i % 2 == 0 { 0x8a4aa8 } else { 0x7a3c98 }).gem((k as f64 - (3 - r) as f64 / 2.) * 0.15, 0.14 - r as f64 * 0.14,
                        (i % 2) as f64 * 0.06, 0.085);
                }
                s.paint(Sculpt::WOOD, 0x7a5a38).bar(5, &arr![0., 0.16, 0., 0.02, 0.04, 0.38, 0., 0.016]).paint(Sculpt::SKIN, 0x629c3e).gem(0.14, 0.28, 0.,
                    0.10);
            }
        }
    }
    pub fn turn_up(s: &Ref<Shape>) -> Ref<Shape> { s.z_up() }
    pub fn cutout(s: &Ref<Shape>, x: i32, tint: i32) {
        s.texture(x, tint);
        s.cut();
        for k in 0..2 {
            let c: f64 = (k as f64 * PI / 2. + 0.7).cos() * 0.5;
            let d: f64 = (k as f64 * PI / 2. + 0.7).sin() * 0.5;
            s.face(&arr![-c, -0.5, -d], &arr![c, -0.5, d], &arr![c, 0.5, d], &arr![-c, 0.5, -d]);
        }
    }
    /// A bottle of potion: three shapes of glass, the brew glowing inside, a cork and a string.
    pub fn bottle(s: &Ref<Shape>, b: Brew) {
        let k: i32 = b.ordinal() % 3;
        let glass: Arr<Arr<f64>> = arr![arr![-0.30, 0., -0.29, 0.15, -0.12, 0.23, 0.04, 0.15, 0.10, 0.07, 0.24, 0.07], arr![-0.30, 0., -0.30, 0.17, 0.02, 0.17,
            0.08, 0.07, 0.24, 0.07], arr![-0.30, 0., -0.30, 0.22, -0.20, 0.20, 0.02, 0.08, 0.12, 0.06, 0.24, 0.065]];
        s.paint(Sculpt::GLOSS, b.color.get()).glow(0.45).lathe(if k == 1 { 6 } else { 14 }, 1., 1., &glass[k]).paint(Sculpt::GLOSS, 0xe8f4f8).lathe(12, 1., 1.,
            &arr![0.20, 0.09, 0.25, 0.09]).paint(Sculpt::WOOD, 0x9a7048).lathe(10, 1., 1., &arr![0.24, 0.06, 0.34, 0.07, 0.345, 0.]).paint(Sculpt::LEATHER,
            0x6a4830).lathe(10, 1., 1., &arr![0.13, 0.085, 0.16, 0.085]).z_up();
    }
    /// A piece of meat: each cut has its own shape, roasted ones are darker with a browned rim.
    pub fn meat(s: &Ref<Shape>, k: meat::Cut, c: i32, raw: bool) {
        let m: i32 = if raw { Sculpt::SKIN } else { Sculpt::LEATHER };
        let bone: i32 = 0xf0e4cc;
        let fat: i32 = if raw { 0xf6e2cc } else { 0xe0b070 };
        let rind: i32 = Gear::dark(c, 0.72);
        match k {
            meat::Cut::HAUNCH => {
                s.paint(m, c).lathe(14, 0.8, 1., &arr![-0.34, 0., -0.30, 0.15, -0.16, 0.25, 0.02, 0.24, 0.16, 0.14, 0.24, 0.06]).paint(m, rind).lathe(14, 0.82,
                    1.02, &arr![-0.02, 0.240, 0.02, 0.243, 0.06, 0.222]).paint(Sculpt::BONE, bone).bar(8, &arr![0., 0., 0.20, 0.045, 0., 0., 0.38,
                    0.042]).gem(0., 0.05, 0.40, 0.068).gem(0., -0.05, 0.40, 0.068);
            }
            meat::Cut::LEG => {
                s.paint(m, c).lathe(12, 0.85, 1., &arr![-0.30, 0., -0.26, 0.11, -0.12, 0.19, 0.04, 0.15, 0.16, 0.06, 0.20, 0.04]).paint(Sculpt::BONE,
                    bone).bar(8, &arr![0., 0., 0.18, 0.032, 0., 0., 0.34, 0.030]).gem(0., 0.034, 0.355, 0.044).gem(0., -0.034, 0.355, 0.044);
            }
            meat::Cut::LONG_LEG => {
                s.paint(m, c).bar(10, &arr![0., -0.12, -0.36, 0.02, 0., -0.10, -0.30, 0.10, 0., -0.04, -0.12, 0.135, 0., 0.06, 0.06, 0.065]).bar(9, &arr![0.,
                    0.06, 0.06, 0.066, 0., 0.02, 0.18, 0.058, 0., -0.06, 0.30, 0.030]).paint(Sculpt::BONE, bone).bar(7, &arr![0., -0.05, 0.28, 0.022, 0.,
                    -0.10, 0.38, 0.020]).gem(0., -0.115, 0.40, 0.032);
            }
            meat::Cut::STEAK => {
                s.paint(Sculpt::SKIN, fat).plate(0.055, 0.10, &arr![-0.38, -0.02, -0.32, -0.22, -0.12, -0.30, 0.10, -0.26, 0.30, -0.22, 0.38, -0.06, 0.34,
                    0.14, 0.18, 0.26, -0.04, 0.24, -0.24, 0.20]).paint(m, c).plate(0.075, 0.10, &arr![-0.32, -0.02, -0.27, -0.18, -0.10, -0.24, 0.08, -0.21,
                    0.25, -0.17, 0.31, -0.05, 0.28, 0.10, 0.14, 0.20, -0.04, 0.18, -0.20, 0.15]).paint(Sculpt::BONE, bone).bar(6, &arr![0.058, -0.18, 0.02,
                    0.020, 0.062, 0.02, 0.00, 0.020, 0.058, 0.16, 0.04, 0.018]).bar(6, &arr![0.060, 0.02, 0.00, 0.018, 0.058, 0.06, 0.20, 0.014]).bar(6,
                    &arr![-0.058, -0.18, 0.02, 0.020, -0.062, 0.02, 0.00, 0.020, -0.058, 0.16, 0.04, 0.018]);
            }
            meat::Cut::CHOP => {
                s.paint(Sculpt::SKIN, fat).plate(0.055, 0.12, &arr![-0.34, 0.02, -0.30, -0.18, -0.12, -0.27, 0.08, -0.20, 0.14, -0.02, 0.06, 0.16, -0.12, 0.24,
                    -0.28, 0.18]).paint(m, c).plate(0.075, 0.12, &arr![-0.28, 0.02, -0.25, -0.13, -0.11, -0.20, 0.04, -0.15, 0.08, -0.01, 0.02, 0.12, -0.12,
                    0.18, -0.24, 0.13]).paint(Sculpt::BONE, bone).bar(7, &arr![0., -0.10, 0.06, 0.036, 0., -0.02, 0.22, 0.030, 0., 0.12, 0.38, 0.028]).gem(0.,
                    0.135, 0.40, 0.040);
            }
            meat::Cut::ROLL => {
                s.paint(m, c).lathe(14, 1., 1., &arr![-0.32, 0., -0.31, 0.14, -0.22, 0.19, 0.22, 0.19, 0.31, 0.14, 0.32, 0.]).paint(Sculpt::SKIN,
                    fat).lathe(14, 1., 1., &arr![-0.328, 0., -0.326, 0.06, -0.322, 0.10]);
                for i in -2..=2 {
                    s.paint(Sculpt::CLOTH, 0xefe2c4).lathe(14, 1., 1., &arr![i as f64 * 0.10 - 0.012, 0.190, i as f64 * 0.10, 0.203, i as f64 * 0.10 + 0.012,
                        0.190]);
                }
                s.paint(Sculpt::HAIR, 0x5a8a3e).bar(4, &arr![0., 0.20, -0.26, 0.010, 0.02, 0.215, 0., 0.012, 0., 0.20, 0.24, 0.008]);
            }
            meat::Cut::TAIL => {
                s.paint(Sculpt::LEATHER, if raw { 0x5c7042 } else { 0x54482c }).lathe(12, 1., 0.8, &arr![-0.32, 0.215, 0.10, 0.15, 0.36, 0.05, 0.40,
                    0.]).paint(Sculpt::SKIN, c).lathe(12, 1., 0.8, &arr![-0.335, 0., -0.33, 0.19, -0.31, 0.20]).paint(Sculpt::BONE, bone).lathe(8, 1., 1.,
                    &arr![-0.350, 0., -0.345, 0.045, -0.33, 0.05]);
                for i in 0..6 {
                    s.paint(Sculpt::LEATHER, if raw { 0x42522e } else { 0x3c321e }).bar(5, &arr![0., 0.17 - i as f64 * 0.020, -0.24 + i as f64 * 0.095,
                        0.040 - i as f64 * 0.004, 0., 0.235 - i as f64 * 0.024, -0.26 + i as f64 * 0.095, 0.004]);
                }
            }
            _ => {}
        }
    }
    pub fn bow(&self, frame: i32) -> Ref<Look> {
        if frame == 0 { return self.item(Items::BOW); }
        self.made.compute_if_absent(cat!("draw ", frame), |k: &Str| {
            let s: Ref<Shape> = Shape::new();
            Bow::make(&s, frame as f64 / Bow::FRAMES as f64);
            return Gear::finish(&s);
        })
    }
    pub fn thing(id: i32) -> Ref<Look> {
        let s: Ref<Shape> = Shape::new();
        let r: Random = Random::new(id as i64);
        let sp: Spell = Spell::of(id);
        if !sp.is_null() {
            Gear::book(&s, sp);
            return Gear::finish(&s);
        }
        let brew: Brew = Brew::of(id);
        if !brew.is_null() {
            Gear::bottle(&s, brew);
            return Gear::finish(&s);
        }
        if !Meat::of(id).is_null() {
            Gear::meat(&s, Meat::of(id).cut.get(), if Meat::set_raw(id) { Meat::of(id).raw_color.get() } else { Meat::of(id).roast_color.get() },
                Meat::set_raw(id));
            return Gear::finish(&s);
        }
        match id {
            Items::BOW => { Bow::make(&s, 0.); }
            Items::ARROW | Items::FIRE_ARROW | Items::ICE_ARROW | Items::VENOM_ARROW => { Bow::arrow(&s, id); }
            Items::STICK => {
                s.paint(Sculpt::WOOD, 0x8a6240).bar(6, &arr![-0.03, 0., -0.4, 0.035, 0.02, 0.02, 0., 0.032, -0.01, -0.01, 0.4, 0.026]).bar(5, &arr![0.02, 0.02,
                    0.05, 0.018, 0.10, 0.05, 0.18, 0.008]);
            }
            Items::COALS => {
                for i in 0..4 {
                    s.paint(Sculpt::STONE, 0x2c2a34).gem(r.next_double() * 0.2 - 0.1, r.next_double() * 0.2 - 0.1, r.next_double() * 0.24 - 0.12, 0.15
                        + r.next_double() * 0.06);
                }
            }
            Items::NIGHTSHARD => {
                for i in 0..4 {
                    s.paint(Sculpt::GLOSS, if i % 2 == 0 { 0x3a2468 } else { 0x5a3c98 }).glow(0.12).blade(&arr![-0.30 + i as f64 * 0.05, -0.09
                        + i as f64 * 0.012, 0.05, 0.05, -0.05, -0.10, 0.08, 0.045, 0.34 - i as f64 * 0.07, -0.01, 0.01, 0.004]);
                }
            }
            Items::RAW_COPPER | Items::RAW_IRON | Items::RAW_GOLD | Items::RAW_EMBER | Items::RAW_FROST | Items::RAW_MOON | Items::RAW_SKY | Items::RAW_STAR => {
                let c: i32 = Materials::color(id);
                for i in 0..5 {
                    s.paint(if i % 2 == 0 { Sculpt::STONE } else { Sculpt::METAL }, if i % 2 == 0 { 0x86827e } else { c }).glow(if i % 2 == 1
                        && id >= Items::RAW_EMBER { 0.4 } else { 0. }).gem(r.next_double() * 0.24 - 0.12, r.next_double() * 0.2 - 0.1,
                        r.next_double() * 0.24 - 0.12, 0.13 + r.next_double() * 0.07);
                }
            }
            Items::COPPER_BAR | Items::IRON_BAR | Items::GOLD_BAR | Items::EMBER_BAR | Items::FROST_BAR | Items::MOON_BAR | Items::SKY_BAR | Items::STAR_BAR => { Gear::ingot(&s, Materials::color(id)); }
            Items::RUBY_GEM | Items::SAPPHIRE_GEM | Items::DIAMOND_GEM | Items::LUMINITE_GEM | Items::AMBER_GEM => {
                let c: i32 = if id == Items::RUBY_GEM { 0xff3448 } else if id == Items::SAPPHIRE_GEM { 0x4284ff } else if id == Items::DIAMOND_GEM { 0xb0f4ff } else if id == Items::LUMINITE_GEM { 0x50ffd6 } else { 0xffa628 };
                Gear::jewel(&s, c, id == Items::LUMINITE_GEM);
            }
            Items::BONES => {
                s.paint(Sculpt::BONE, 0xe8dcc0).bar(8, &arr![0., 0., -0.28, 0.045, 0., 0., 0.28, 0.045]).gem(0., 0.06, 0.32, 0.085).gem(0., -0.06, 0.32,
                    0.085).gem(0., 0.06, -0.32, 0.085).gem(0., -0.06, -0.32, 0.085);
            }
            Items::HIDE => {
                s.paint(Sculpt::LEATHER, 0x9a6a44).plate(0.03, 0.1, &arr![-0.36, -0.22, -0.10, -0.30, 0.16, -0.26, 0.38, -0.30, 0.32, 0., 0.38, 0.28, 0.10,
                    0.24, -0.14, 0.30, -0.36, 0.24, -0.30, 0.]);
            }
            Items::FEATHER => {
                s.paint(Sculpt::FEATHER, 0xf0e8dc).blade(&arr![-0.38, -0.01, 0.01, 0.004, -0.22, -0.08, 0.06, 0.006, 0.10, -0.11, 0.08, 0.006, 0.34, -0.05,
                    0.05, 0.005, 0.42, 0., 0.002, 0.001]).paint(Sculpt::BONE, 0xd8c8a8).bar(5, &arr![0., 0., -0.46, 0.010, 0., 0., 0.30, 0.006]);
            }
            Items::MEAT | Items::ROAST => {
                let c: i32 = if id == Items::MEAT { 0xc84a4a } else { 0x8a4a28 };
                s.paint(if id == Items::MEAT { Sculpt::SKIN } else { Sculpt::LEATHER }, c).lathe(12, 0.8, 1., &arr![-0.30, 0., -0.24, 0.16, -0.08, 0.25, 0.10,
                    0.20, 0.20, 0.08, 0.22, 0.05]).paint(Sculpt::BONE, 0xf0e4cc).bar(8, &arr![0., 0., 0.18, 0.04, 0., 0., 0.38, 0.04]).gem(0., 0.045, 0.40,
                    0.065).gem(0., -0.045, 0.40, 0.065);
            }
            Items::EGG => {
                s.paint(Sculpt::BONE, 0xf4e6cc).lathe(14, 1., 1., &arr![-0.24, 0., -0.21, 0.11, -0.08, 0.19, 0.06, 0.18, 0.18, 0.11, 0.27, 0.]).z_up();
            }
            Items::FRIED_EGG => {
                s.paint(Sculpt::SKIN, 0xfaf6ee).lathe(14, 1., 0.86, &arr![-0.03, 0., -0.03, 0.32, 0., 0.33, 0.03, 0.26, 0.035, 0.]).paint(Sculpt::GLOSS,
                    0xf8b030).lathe(12, 1., 1., &arr![0.03, 0.15, 0.08, 0.12, 0.11, 0.]).z_up();
            }
            Items::JELLY => {
                s.paint(Sculpt::GLOSS, 0x348926).lathe(26, 1., 1., &arr![-0.17, 0., -0.17, 0.225, -0.13, 0.272, -0.04, 0.242, 0.07, 0.22, 0.14, 0.186, 0.18,
                    0.137, 0.20, 0.08, 0.21, 0.]).z_up();
                for i in 0..8 {
                    let a: f64 = i as f64 * 0.7854;
                    s.paint(Sculpt::GLOSS, if i % 2 == 0 { 0x4eba27 } else { 0x81db39 }).gem(0.206 * a.sin(), -0.117, 0.206 * a.cos(), 0.073);
                    s.paint(Sculpt::GLOSS, 0xd4ff94).glow(0.22).gem(0.185 * a.sin(), 0.116, 0.185 * a.cos(), if i % 3 == 0 { 0.035 } else { 0.017 });
                }
            }
            Items::FANG => {
                s.paint(Sculpt::BONE, 0xf0e6d0).bar(8, &arr![0., -0.05, -0.30, 0.09, 0., 0.03, -0.05, 0.075, 0., 0.06, 0.16, 0.045, 0., 0.02, 0.36, 0.002]);
            }
            Items::ANTLER => {
                s.paint(Sculpt::BONE, 0xd8c09a).bar(7, &arr![0., -0.10, -0.36, 0.045, 0., 0., -0.12, 0.04, 0., -0.02, 0.16, 0.032, 0., 0.12, 0.38,
                    0.004]).bar(6, &arr![0., 0., -0.12, 0.03, 0., 0.18, 0.02, 0.004]).bar(6, &arr![0., -0.02, 0.12, 0.026, 0., -0.18, 0.26, 0.004]);
            }
            Items::PESO => { Gear::money(&s, 1); }
            Items::BERRIES => { Gear::berries(&s); }
            Items::BUTTER => {
                s.paint(Sculpt::SKIN, 0xf6dc7a).box_(0., 0., 0., 0.16, 0.09, 0.26).paint(Sculpt::CLOTH, 0xf0ead8).box_(0., -0.10, 0., 0.24, 0.02, 0.34);
            }
            Items::APPLE => {
                s.paint(Sculpt::GLOSS, 0xd8342c).lathe(14, 1., 1., &arr![-0.22, 0., -0.20, 0.13, -0.06, 0.24, 0.08, 0.24, 0.17, 0.14, 0.13,
                    0.]).paint(Sculpt::WOOD, 0x6a4a2c).bar(5, &arr![0., 0., 0.13, 0.018, 0.02, 0., 0.27, 0.012]).z_up();
            }
            Items::GRAVEBELL => {
                s.paint(Sculpt::METAL, 0xb89038).lathe(16, 1., 1., &arr![-0.34, 0.30, -0.30, 0.26, -0.10, 0.20, 0.06, 0.14, 0.10, 0.]).paint(Sculpt::WOOD,
                    0x3a2c30).bar(8, &arr![0., 0., 0.10, 0.04, 0., 0., 0.40, 0.05]).z_up();
            }
            Items::QUILTS => {
                for i in -1..=1 {
                    s.paint(Sculpt::CLOTH, if i < 0 { 0x46636a } else if i == 0 { 0xdaa354 } else { 0xb15264 }).box_(0., 0.115 * i as f64, 0., 0.29, 0.052,
                        0.22);
                    for j in -3..=3 {
                        s.paint(Sculpt::CLOTH, 0xf6d99b).bar(6, &arr![j as f64 * 0.08, 0.115 * i as f64, 0.22, 0.007, j as f64 * 0.08,
                            0.115 * i as f64 - 0.038, 0.23, 0.005]);
                    }
                }
                for j in arr![-1, 1].iter() { s.paint(Sculpt::LEATHER, 0x654433).box_(0.158 * j as f64, 0., 0., 0.023, 0.181, 0.232); }
            }
            Items::MENDING => {
                for i in -1..=1 {
                    s.at(i as f64 * 0.196, 0., 0.).paint(Sculpt::WOOD, 0xc3935d).lathe(18, 1., 1., &arr![-0.16, 0., -0.16, 0.098, -0.13, 0.098, -0.13, 0.043,
                        0.13, 0.043, 0.13, 0.098, 0.16, 0.098, 0.16, 0.]);
                    for j in -6..=6 {
                        s.paint(Sculpt::CLOTH, if i < 0 { 0x9f3640 } else if i == 0 { 0x48777f } else { 0xffcc64 }).bar(16, &arr![0., 0.,
                            j as f64 * 0.019 - 0.009, 0.085, 0., 0., j as f64 * 0.019 + 0.008, 0.084]);
                    }
                }
                s.at(0., 0., 0.).paint(Sculpt::METAL, 0xfafade).bar(6, &arr![-0.24, -0.1, -0.16, 0.009, 0.21, -0.1, 0.24, 0.002]).z_up();
            }
            Items::TEACUPS => {
                for j in arr![-1, 1].iter() {
                    s.at(j as f64 * 0.18, 0., 0.).paint(Sculpt::GLOSS, 0xffebc5).lathe(24, 1., 1., &arr![-0.11, 0., -0.11, 0.08, -0.06, 0.125, 0.10, 0.145,
                        0.11, 0.132, -0.04, 0.107, -0.08, 0.]).bar(9, &arr![j as f64 * 0.12, 0., 0.08, 0.014, j as f64 * 0.20, 0., 0.07, 0.016,
                        j as f64 * 0.207, 0., -0.005, 0.016, j as f64 * 0.12, 0., -0.05, 0.014]).paint(Sculpt::METAL, 0xcf9347).lathe(24, 1., 1., &arr![0.08,
                        0.144, 0.097, 0.148]);
                }
                s.at(0., 0., 0.).z_up();
            }
            Items::DROWSE => {
                s.paint(Sculpt::SKIN, 0xc8a0c0).lathe(12, 1.15, 0.8, &arr![-0.34, 0., -0.30, 0.13, -0.14, 0.21, 0.14, 0.21, 0.30, 0.13, 0.34, 0.]);
                for i in -2..=2 {
                    s.paint(Sculpt::GLOW, 0xb8a0ff).glow(0.4).bar(4, &arr![-0.14, 0.13, i as f64 * 0.12 - 0.03, 0.012, 0., 0.165, i as f64 * 0.12, 0.020, 0.14,
                        0.13, i as f64 * 0.12 + 0.03, 0.012]);
                }
            }
            Items::SHROOM => {
                s.paint(Sculpt::SKIN, 0xf0e2cc).lathe(10, 1., 1., &arr![-0.26, 0., -0.26, 0.09, 0., 0.07]).paint(Sculpt::SKIN, 0xc8483a).lathe(14, 1., 1.,
                    &arr![-0.02, 0., -0.03, 0.26, 0.06, 0.25, 0.18, 0.15, 0.23, 0.]).z_up();
            }
            Items::STEW | Items::PIE => {
                let c: i32 = if id == Items::STEW { 0xb87848 } else { 0xb0344a };
                s.paint(if id == Items::STEW { Sculpt::WOOD } else { Sculpt::SKIN }, if id == Items::STEW { 0x8a5c38 } else { 0xd8a860 }).lathe(16, 1., 1.,
                    &arr![-0.18, 0., -0.18, 0.16, 0., 0.30, 0.08, 0.33, 0.08, 0.29, 0.04, 0.28]).paint(Sculpt::SKIN, c).lathe(16, 1., 1., &arr![0.05, 0.285,
                    0.06, 0.]).z_up();
                for i in 0..4 {
                    s.paint(Sculpt::SKIN, if id == Items::STEW { 0xe8d0a8 } else { 0xe0b068 }).gem((i as f64 * 1.7).cos() * 0.14, 0.08,
                        (i as f64 * 1.7).sin() * 0.14, 0.055);
                }
            }
            Items::BREAD => {
                s.paint(Sculpt::SKIN, 0xd8954a).lathe(12, 1.15, 0.8, &arr![-0.38, 0., -0.34, 0.12, -0.18, 0.20, 0.18, 0.20, 0.34, 0.12, 0.38, 0.]);
                for i in -2..=2 {
                    s.paint(Sculpt::SKIN, 0xf4cf8a).bar(4, &arr![-0.14, 0.13, i as f64 * 0.12 - 0.03, 0.012, 0., 0.165, i as f64 * 0.12, 0.020, 0.14, 0.13,
                        i as f64 * 0.12 + 0.03, 0.012]);
                }
            }
            Items::HONEY => {
                s.paint(Sculpt::GLOSS, 0xf0a828).glow(0.12).lathe(12, 1., 1., &arr![-0.30, 0., -0.30, 0.19, -0.24, 0.24, 0.06, 0.24, 0.14,
                    0.17]).paint(Sculpt::CLOTH, 0xe8d8b0).lathe(12, 1., 1., &arr![0.14, 0.21, 0.16, 0.22, 0.24, 0.19, 0.27, 0.]).paint(Sculpt::LEATHER,
                    0x9a5a34).lathe(12, 1., 1., &arr![0.125, 0.18, 0.15, 0.185]).z_up();
            }
            Items::FISH | Items::GRILLED_FISH => {
                let c: i32 = if id == Items::FISH { 0x7fb0c8 } else { 0xc07a3c };
                s.paint(if id == Items::FISH { Sculpt::GLOSS } else { Sculpt::SKIN }, c).lathe(12, 0.45, 1., &arr![-0.40, 0., -0.34, 0.08, -0.16, 0.17, 0.08,
                    0.15, 0.26, 0.05]).plate(0.012, 0.4, &arr![0.24, 0., 0.44, 0.17, 0.38, 0., 0.44, -0.17]).plate(0.012, 0.4, &arr![-0.10, 0.13, 0.04, 0.26,
                    0.12, 0.12]).paint(Sculpt::GLOSS, 0x1a1c22).gem(0.05, 0.04, -0.28, 0.024).gem(-0.05, 0.04, -0.28, 0.024);
                if id == Items::GRILLED_FISH {
                    for i in 0..3 {
                        s.paint(Sculpt::LEATHER, 0x5a3218).bar(4, &arr![0.062, -0.08, -0.18 + i as f64 * 0.12, 0.010, 0.070, 0.09, -0.14 + i as f64 * 0.12,
                            0.010]);
                    }
                }
            }
            Items::FIBER => {
                for i in 0..7 {
                    s.paint(Sculpt::HAIR, if i % 2 == 0 { 0xa8b85a } else { 0x8a9a48 }).bar(4, &arr![-0.1 + i as f64 * 0.033, 0., -0.38, 0.012, -0.05
                        + i as f64 * 0.016, 0.03, 0., 0.014, -0.12 + i as f64 * 0.04, 0., 0.38, 0.006]);
                }
                s.paint(Sculpt::HAIR, 0x7a6a3a).lathe(8, 1., 0.5, &arr![-0.05, 0.085, 0.05, 0.085]);
            }
            Items::SHOT => {
                for i in 0..5 {
                    s.paint(Sculpt::METAL, 0xd89a4a).at((i % 3) as f64 * 0.16 - 0.16, (i / 3) as f64 * 0.16 - 0.08, 0.).lathe(8, 1., 1., &arr![-0.20, 0.,
                        -0.20, 0.06, 0.06, 0.06]).paint(Sculpt::METAL, 0x8a8f9c).lathe(8, 1., 1., &arr![0.06, 0.055, 0.16, 0.04, 0.22, 0.]);
                }
                s.at(0., 0., 0.);
            }
            Items::SHELLS => {
                for i in 0..4 {
                    s.paint(Sculpt::METAL, 0xe0b04a).at((i % 2) as f64 * 0.22 - 0.11, (i / 2) as f64 * 0.22 - 0.11, 0.).lathe(10, 1., 1., &arr![-0.24, 0.,
                        -0.24, 0.10, -0.12, 0.10]).paint(Sculpt::LEATHER, 0xb0392e).lathe(10, 1., 1., &arr![-0.12, 0.092, 0.20, 0.092, 0.22, 0.]);
                }
                s.at(0., 0., 0.);
            }
            Items::POWDER => {
                s.paint(Sculpt::CLOTH, 0x9a7a54).lathe(12, 1., 1., &arr![-0.24, 0., -0.22, 0.18, -0.05, 0.24, 0.10, 0.15, 0.14, 0.07, 0.22, 0.13, 0.22,
                    0.]).z_up().paint(Sculpt::METAL, 0xe05030).box_(0., 0.13, 0., 0.09, 0.012, 0.09);
            }
            Items::RELIC => {
                s.paint(Sculpt::METAL, 0xe8b84a).lathe(14, 1., 1., &arr![-0.20, 0.24, -0.17, 0.21, -0.02, 0.17, 0.10, 0.11, 0.15,
                    0.]).z_up().paint(Sculpt::METAL, 0xb8863a).box_(0., 0.20, 0., 0.05, 0.06, 0.03).paint(Sculpt::GLOW, 0x9fe8ff).glow(0.8).box_(0., -0.20, 0.,
                    0.05, 0.05, 0.05);
            }
            Items::CORE => {
                s.paint(Sculpt::STONE, 0x7a7670).lathe(8, 1., 1., &arr![-0.12, 0., -0.12, 0.28, 0.12, 0.28, 0.12, 0.20, 0.05, 0.19]).paint(Sculpt::GLOW,
                    0x58f0dc).glow(1.).lathe(10, 1., 1., &arr![0.04, 0.19, 0.12, 0.12, 0.15, 0.]);
            }
            Items::GLIDER => { Gear::glider(&s); }
            Items::BOAT => { Boat::hull(&s); }
            Items::SAIL => { Boat::sail(&s); }
            Items::TONIC => {
                s.paint(Sculpt::GLOSS, 0x5ad0a0).lathe(12, 1., 1., &arr![-0.30, 0., -0.28, 0.16, -0.10, 0.22, 0.04, 0.15, 0.10, 0.07, 0.22,
                    0.07]).paint(Sculpt::WOOD, 0x9a7048).lathe(10, 1., 1., &arr![0.20, 0.06, 0.32, 0.07, 0.32, 0.]).z_up();
            }
            Items::OGREBONE => {
                s.paint(Sculpt::BONE, 0xe0d2b0).bar(9, &arr![0., 0., -0.30, 0.085, 0., 0.01, 0.30, 0.075]).gem(0., 0.10, 0.34, 0.13).gem(0., -0.10, 0.34,
                    0.13).gem(0., 0.11, -0.34, 0.14).gem(0., -0.11, -0.34, 0.14).paint(Sculpt::BONE, 0xb8a47c).bar(5, &arr![0.06, 0.02, -0.12, 0.012, 0.075,
                    0.04, 0.10, 0.010]);
            }
            Items::SINEW => {
                for i in 0..6 {
                    let y: f64 = -0.10 + i as f64 * 0.04;
                    s.paint(Sculpt::LEATHER, if i % 2 == 0 { 0x7c8c6c } else { 0x9aa888 }).bar(6, &arr![y, 0.03 * (i as f64).sin(), -0.38, 0.02, -y * 0.4,
                        0.05 * ((i * 2) as f64).cos(), 0., 0.034, y * 0.9, 0., 0.38, 0.016]);
                }
                s.paint(Sculpt::LEATHER, 0x5c6a50).lathe(9, 1., 0.8, &arr![-0.04, 0.13, 0.04, 0.13]);
            }
            Items::MIMICWOOD => {
                s.paint(Sculpt::WOOD, 0x8c5a34).box_(0., 0., 0., 0.30, 0.07, 0.13).paint(Sculpt::WOOD, 0x6a4024).box_(0., 0.02, 0.02, 0.31, 0.02, 0.135);
                for i in -3..=3 {
                    s.paint(Sculpt::BONE, 0xf4ead0).bar(5, &arr![i as f64 * 0.075, 0.07, 0.10, 0.026, i as f64 * 0.075, 0.17, 0.11, 0.002]);
                }
                s.paint(Sculpt::GLOW, 0xffd040).glow(0.9).gem(-0.14, 0., 0.14, 0.035).gem(0.14, 0., 0.14, 0.035);
            }
            Items::SILK => {
                s.paint(Sculpt::CLOTH, 0xeceef8).lathe(14, 1., 1., &arr![-0.22, 0., -0.20, 0.13, -0.08, 0.22, 0.08, 0.22, 0.20, 0.13, 0.22, 0.]);
                for i in 0..5 {
                    let t: f64 = i as f64 * 0.63;
                    s.paint(Sculpt::CLOTH, 0xffffff).bar(4, &arr![t.cos() * 0.23, t.sin() * 0.23, -0.12, 0.012, 0., 0.235, 0.02 * i as f64, 0.012,
                        -t.cos() * 0.23, t.sin() * 0.2, 0.14, 0.012]);
                }
            }
            Items::VENOMFANG => {
                s.paint(Sculpt::BONE, 0xe8e0c0).bar(8, &arr![0., -0.07, -0.32, 0.10, 0., 0.03, -0.06, 0.08, 0., 0.05, 0.16, 0.045, 0., -0.01, 0.36,
                    0.002]).paint(Sculpt::LEATHER, 0x4a3c38).lathe(9, 1., 1., &arr![-0.38, 0., -0.38, 0.13, -0.26, 0.12]).paint(Sculpt::GLOW,
                    0x9ce04a).glow(0.8).gem(0., -0.03, 0.40, 0.05).gem(0., 0.06, 0.12, 0.035);
            }
            Items::CHITIN => {
                for i in 0..4 {
                    s.paint(Sculpt::METAL, if i % 2 == 0 { 0xb4702c } else { 0xd89040 }).at(0., -0.02 + i as f64 * 0.035, -0.24 + i as f64 * 0.15).lathe(14,
                        1.3, 0.5, &arr![-0.10, 0., -0.08, 0.16, 0.02, 0.21, 0.10, 0.18, 0.11, 0.]);
                }
                s.at(0., 0., 0.);
            }
            Items::ROYALJELLY => {
                s.paint(Sculpt::GLOSS, 0xf8dc7a).glow(0.5).lathe(8, 1., 1., &arr![-0.24, 0., -0.22, 0.20, 0.04, 0.24, 0.16, 0.18, 0.22,
                    0.02]).z_up().paint(Sculpt::METAL, 0xf2c24e).lathe(8, 1., 1., &arr![0.16, 0.20, 0.20, 0.22, 0.28, 0.20]).z_up().paint(Sculpt::GLOW,
                    0xfff4b0).glow(1.).gem(0., 0.30, 0., 0.06);
            }
            Items::WRAITHCLOTH => {
                s.paint(Sculpt::CLOTH, 0x4a5270).plate(0.02, 0., &arr![-0.36, -0.26, -0.18, -0.30, 0.10, -0.22, 0.34, -0.08, 0.24, 0.02, 0.38, 0.12, 0.22,
                    0.26, 0.32, 0.28, -0.04, 0.22, -0.30]).paint(Sculpt::GLOW, 0x9adcff).glow(0.7).bar(4, &arr![0.025, -0.18, -0.12, 0.008, 0.025, 0., 0.06,
                    0.010, 0.025, 0.16, -0.06, 0.008]);
            }
            Items::DRAGONSCALE => {
                for i in 0..3 {
                    s.paint(Sculpt::METAL, if i == 1 { 0xc8503a } else { 0xa03828 }).at((i - 1) as f64 * 0.16, (i % 2) as f64 * 0.06,
                        if i == 1 { 0.10 } else { -0.06 }).plate(0.03, 0., &arr![-0.28, -0.15, -0.10, -0.16, 0.10, 0., 0.30, 0.16, 0.10, 0.15, -0.10]);
                }
                s.at(0., 0., 0.);
            }
            Items::DRAGONTOOTH => {
                s.paint(Sculpt::BONE, 0xf4ead2).bar(9, &arr![0., -0.10, -0.36, 0.13, 0., 0.04, -0.10, 0.11, 0., 0.08, 0.14, 0.065, 0., 0., 0.42,
                    0.002]).paint(Sculpt::METAL, 0xb0463a).lathe(10, 1., 1., &arr![-0.42, 0., -0.42, 0.15, -0.32, 0.145]);
            }
            Items::DRAGONHEART => {
                s.paint(Sculpt::GLOSS, 0xd8302c).glow(0.55).gem(-0.09, 0.06, 0., 0.19).gem(0.09, 0.06, 0., 0.19).lathe(10, 1., 0.8, &arr![-0.32, 0., -0.10,
                    0.20, 0.06, 0.26, 0.10, 0.]).z_up().paint(Sculpt::GLOW, 0xffb050).glow(1.).gem(0., 0.02, 0.16, 0.06).paint(Sculpt::METAL, 0x8a2420).bar(7,
                    &arr![0., 0.18, 0., 0.06, 0.05, 0.34, 0., 0.045]);
            }
            Items::MINOHORN => {
                s.paint(Sculpt::BONE, 0xe8dcc0).bar(10, &arr![-0.30, 0.16, 0., 0.012, -0.20, -0.02, 0., 0.05, 0., -0.12, 0., 0.085, 0.20, -0.04, 0., 0.11,
                    0.30, 0.14, 0., 0.13]).paint(Sculpt::METAL, 0xd8a83c).bar(10, &arr![0.27, 0.09, 0., 0.135, 0.31, 0.16, 0., 0.142]).bar(10, &arr![-0.05,
                    -0.11, 0., 0.085, 0.01, -0.125, 0., 0.098]);
            }
            Items::SHADEHEART => { Gear::heart(&s, 0x2a2440, 0x6a4ad8, 0x7af0e0); }
            Items::WINTERHEART => { Gear::heart(&s, 0x4a90c0, 0xa8e4ff, 0xe8fbff); }
            Items::CINDERHEART => { Gear::heart(&s, 0x2c1c18, 0xff6a20, 0xffd060); }
            Items::LIVINGSTONE => {
                for i in 0..4 {
                    s.paint(Sculpt::STONE, if i % 2 == 0 { 0x9a9c98 } else { 0x84888a }).gem(r.next_double() * 0.16 - 0.08, r.next_double() * 0.16 - 0.08,
                        r.next_double() * 0.2 - 0.1, 0.20 + r.next_double() * 0.06);
                }
                s.paint(Sculpt::GLOW, 0x8cf0a0).glow(0.8).gem(0.06, 0.10, 0.16, 0.06).gem(-0.10, -0.02, 0.17, 0.045).gem(0.03, 0.19, -0.02, 0.05);
            }
            _ => { Gear::keepsake(&s, Trinket::of(id)); }
        }
        if id < Items::BOW { Handcraft::finish(&s, id); }
        Gear::finish(&s)
    }
    /// The hang glider: a cloth wing on a light frame; the grips are at the origin.
    pub fn keepsake(s: &Ref<Shape>, which: Trinket) {
        if which.is_null() {
            s.paint(Sculpt::LEATHER, 0x7d4732).box_(0., 0., 0., 0.23, 0.16, 0.18);
            return;
        }
        let brass: i32 = 0xdba648;
        match which {
            Trinket::VOW_RING | Trinket::HOLLOW_CROWN => {
                s.paint(Sculpt::METAL, brass).lathe(32, 1., 1., &arr![-0.06, 0.18, -0.06, 0.23, 0.06, 0.23, 0.06, 0.18, -0.06, 0.18]);
                if which == Trinket::VOW_RING { s.paint(Sculpt::GLOSS, 0xc93265).gem(0., -0.24, 0., 0.092); } else {
                    for i in 0..10 {
                        let a: f64 = i as f64 * PI * 0.2;
                        let x: f64 = 0.201 * a.sin();
                        let y: f64 = 0.201 * a.cos();
                        s.paint(Sculpt::METAL, brass).bar(6, &arr![x, y, 0.052, 0.062, x * 1.13, y * 1.13, if i % 2 == 0 { 0.23 } else { 0.14 }, 0.01]);
                        s.paint(Sculpt::GLOSS, 0x763ca5).gem(x * 1.16, y * 1.16, 0., 0.035);
                    }
                }
                s.z_up();
            }
            Trinket::COMPASS => {
                s.paint(Sculpt::METAL, brass).lathe(32, 1., 1., &arr![-0.07, 0., -0.07, 0.2, 0., 0.25, 0.055, 0.245, 0.055, 0.22, 0., 0.20]);
                s.paint(Sculpt::CLOTH, 0xe1d6a0).lathe(32, 1., 1., &arr![0.02, 0.225, 0.02, 0.]);
                for j in arr![-1, 1].iter() {
                    s.paint(Sculpt::METAL, if j == 1 { 0xc43732 } else { 0x2a536b }).bar(5, &arr![0., 0., 0.039, 0.032, 0.11 * j as f64, 0.145 * j as f64,
                        0.04, 0.004]);
                }
                s.paint(Sculpt::METAL, brass).gem(0., 0., 0.05, 0.02);
            }
            Trinket::CHALICE => {
                s.paint(Sculpt::METAL, brass).lathe(24, 1., 1., &arr![-0.30, 0., -0.3, 0.16, -0.26, 0.15, -0.22, 0.038, -0.04, 0.038, 0., 0.125, 0.09, 0.19,
                    0.27, 0.209, 0.27, 0.18, 0.11, 0.17, 0.02, 0.]).paint(Sculpt::GLOSS, 0xf85027).gem(0., -0.18, 0.12, 0.042).z_up();
            }
            Trinket::GRIMOIRE => {
                Gear::book(s, Spell::TEMPEST);
                // Lay the covers flat to attach the moth clasp before turning upright.
                s.warp(&fun!(move |v: &Arr<f64>| {
                    for i in arr![1, 4].iter() {
                        let t: f64 = v[i];
                        v.set(i, -v[i + 1]);
                        v.set(i + 1, t);
                    }
                }));
            }
            Trinket::SATCHEL => {
                s.paint(Sculpt::LEATHER, 0x76442c).box_(0., 0., 0., 0.27, 0.22, 0.14).paint(Sculpt::LEATHER, 0xac7041).box_(0., 0.1, 0.148, 0.275, 0.12, 0.02);
                for i in arr![-1, 1].iter() {
                    s.paint(Sculpt::LEATHER, 0x41281f).box_(i as f64 * 0.14, 0., 0.17, 0.026, 0.206, 0.019).paint(Sculpt::METAL, brass).box_(i as f64 * 0.14,
                        0., 0.196, 0.04, 0.038, 0.013);
                }
            }
            Trinket::KEY => {
                s.paint(Sculpt::METAL, brass).at(0., 0.2, 0.).lathe(16, 1., 1., &arr![-0.03, 0.095, -0.03, 0.145, 0.03, 0.145, 0.03, 0.095, -0.03,
                    0.095]).at(0., 0., 0.).bar(10, &arr![0., 0.09, 0., 0.03, 0., -0.34, 0., 0.03]).box_(0.06, -0.30, 0., 0.069, 0.045, 0.026).box_(0.05, -0.19,
                    0., 0.054, 0.02, 0.023);
            }
            Trinket::ROPE => {
                for i in 0..116 {
                    let a: f64 = i as f64 * 0.32;
                    let b: f64 = a + 0.32;
                    s.paint(Sculpt::CLOTH, if i % 2 == 0 { 0xa56c41 } else { 0xdbac7d }).bar(7, &arr![0.23 * a.cos(), 0.23 * a.sin(), 0.007 * a, 0.032,
                        0.23 * b.cos(), 0.23 * b.sin(), 0.007 * b, 0.032]);
                }
            }
            Trinket::DRAUGHT => {
                s.paint(Sculpt::GLOSS, 0x5abcb8).lathe(24, 1., 1., &arr![-0.26, 0., -0.23, 0.15, -0.14, 0.21, 0.02, 0.20, 0.13, 0.065, 0.2,
                    0.065]).paint(Sculpt::METAL, brass).lathe(16, 1., 1., &arr![0.18, 0.083, 0.22, 0.083]).paint(Sculpt::WOOD, 0xa05436).bar(8, &arr![0., 0.,
                    0.2, 0.05, 0., 0., 0.29, 0.056]).z_up();
            }
            _ => {}
        }
    }
    pub fn glider(s: &Ref<Shape>) {
        let n: i32 = 8;
        for side in (-1..=1).step_by(2) {
            for i in 0..n {
                let a: f64 = i as f64 / n as f64;
                let b: f64 = (i + 1) as f64 / n as f64;
                let xa: f64 = side as f64 * a * 1.25;
                let xb: f64 = side as f64 * b * 1.25;
                let ya: f64 = 0.55 - a * a * 0.34;
                let yb: f64 = 0.55 - b * b * 0.34;
                let fa: f64 = 0.55 - a * 0.30;
                let fb: f64 = 0.55 - b * 0.30;
                let ba: f64 = -0.50 + a * 0.18;
                let bb: f64 = -0.50 + b * 0.18;
                let c: i32 = if i % 4 == 1 { 0xe0b04a } else if i % 4 == 3 { 0xd8ccb0 } else { 0x2c6a7c };
                s.paint(Sculpt::CLOTH, c);
                let p: Arr<f64> = arr![xa, ya, fa];
                let q: Arr<f64> = arr![xb, yb, fb];
                let u: Arr<f64> = arr![xb, yb - 0.05, bb];
                let v: Arr<f64> = arr![xa, ya - 0.05, ba];
                if side > 0 {
                    s.face(&p, &q, &u, &v);
                    s.face(&q, &p, &v, &u);
                } else {
                    s.face(&q, &p, &v, &u);
                    s.face(&p, &q, &u, &v);
                }
            }
        }
        for side in (-1..=1).step_by(2) {
            s.paint(Sculpt::WOOD, 0x8a6240).bar(6, &arr![0., 0.56, 0.56, 0.018, side as f64 * 0.62, 0.47, 0.40, 0.016, side as f64 * 1.26, 0.22, 0.24,
                0.010]).bar(6, &arr![side as f64 * 0.27, 0., 0., 0.016, side as f64 * 0.30, 0.50, 0.10, 0.014]);
        }
        s.bar(6, &arr![-0.30, 0., 0., 0.017, 0.30, 0., 0., 0.017]).bar(6, &arr![0., 0.56, 0.56, 0.016, 0., 0.50, -0.52, 0.012]);
    }
    // A heart of stone, ice or embers: splinters around something that shines through the gaps.
    /// Bevel rings catch the light on the same mesh in hand, in the bag and on the ground.
    pub fn ingot(s: &Ref<Shape>, color: i32) {
        let rings: Arr<Arr<Arr<f64>>> = grid![Arr<f64>; 4, 8];
        let widths: Arr<f64> = arr![0.18, 0.20, 0.147, 0.13];
        let lengths: Arr<f64> = arr![0.36, 0.38, 0.33, 0.31];
        let y: Arr<f64> = arr![-0.09, -0.067, 0.074, 0.09];
        for j in 0..4 {
            let w: f64 = widths[j];
            let l: f64 = lengths[j];
            let b: f64 = 0.025;
            rings.set(j, arr![arr![-w + b, y[j], -l], arr![w - b, y[j], -l], arr![w, y[j], -l + b], arr![w, y[j], l - b], arr![w - b, y[j], l], arr![-w + b,
                y[j], l], arr![-w, y[j], l - b], arr![-w, y[j], -l + b]]);
        }
        for i in 0..8 {
            let n: i32 = (i + 1) % 8;
            for j in 0..3 {
                let c: i32 = if j == 2 { Gear::mixed(color, 0xfff5cf, 0.46) } else if j == 0 { Gear::dark(color,
                    0.64) } else if i & 1 == 1 { Gear::mixed(color, 0xffe4bb, 0.22) } else { color };
                s.paint(Sculpt::METAL, c).face(&rings[j][i], &rings[j + 1][i], &rings[j + 1][n], &rings[j][n]);
            }
            let top: Arr<f64> = arr![0., 0.09, 0.];
            let bottom: Arr<f64> = arr![0., -0.09, 0.];
            s.paint(Sculpt::METAL, Gear::mixed(color, 0xffffff, 0.14)).face(&top, &rings[3][n], &rings[3][i], &top);
            s.paint(Sculpt::METAL, Gear::dark(color, 0.65)).face(&bottom, &rings[0][i], &rings[0][n], &bottom);
        }
        for sign in arr![-1, 1].iter() {
            for end in arr![-1, 1].iter() {
                s.paint(Sculpt::METAL, Gear::dark(color, 0.46)).bar(5, &arr![0., 0.092, 0.107 * sign as f64, 0.009, 0.072 * end as f64, 0.092, 0., 0.009]);
            }
        }
    }
    pub fn jewel(s: &Ref<Shape>, c: i32, luminous: bool) {
        let n: i32 = 16;
        let ring: Arr<Arr<Arr<f64>>> = grid![f64; 3, n, 3];
        for j in 0..3 {
            for i in 0..n {
                let angle: f64 = 2. * PI * (i as f64 + (if j == 2 { 0.5 } else { 0. })) / n as f64;
                let r: f64 = if j == 2 { 0.146 } else { 0.266 };
                ring[j].clone().set(i, arr![angle.cos() * r, angle.sin() * r, if j == 2 { 0.158 } else { 0.025 + j as f64 * 0.027 }]);
            }
        }
        let tip: Arr<f64> = arr![0., 0., -0.30];
        let table: Arr<f64> = arr![0., 0., 0.158];
        for i in 0..n {
            let next: i32 = (i + 1) % n;
            let a: i32 = Gear::mixed(c, 0x241441, (i % 3) as f64 * 0.21 + 0.12);
            let b: i32 = Gear::mixed(c, 0xfaffff, if i % 3 == 0 { 0.63 } else { 0.22 });
            let glow: f64 = if luminous { 0.48 } else { 0.095 };
            s.paint(Sculpt::GLOSS, a).glow(glow).face(&tip, &ring[0][next], &ring[0][i], &tip);
            s.paint(Sculpt::GLOSS, b).glow(glow).face(&ring[0][i], &ring[0][next], &ring[1][next], &ring[1][i]);
            s.paint(Sculpt::GLOSS, if i % 2 == 0 { c } else { b }).glow(glow).face(&ring[1][i], &ring[1][next], &ring[2][i], &ring[2][i]);
            s.paint(Sculpt::GLOSS, if i % 2 == 0 { b } else { a }).glow(glow).face(&ring[1][next], &ring[2][next], &ring[2][i], &ring[2][i]);
            s.paint(Sculpt::GLOSS, Gear::mixed(c, 0xffffff, 0.23)).glow(glow).face(&table, &ring[2][i], &ring[2][next], &table);
        }
        s.z_up();
    }
    pub fn berries(s: &Ref<Shape>) {
        let red: Arr<i32> = arr![0xa41e43, 0xc42a39, 0x8f1843, 0xe13c47, 0xbd1640, 0xaa2448];
        for i in 0..6 {
            let a: f64 = i as f64 * 1.257;
            let q: f64 = if i == 5 { 0. } else { 0.145 };
            let x: f64 = a.cos() * q;
            let y: f64 = if i == 5 { -0.143 } else { -0.04 + 0.045 * (3. * a).sin() };
            let z: f64 = a.sin() * q;
            s.paint(Sculpt::WOOD, 0x56592a).bar(5, &arr![0.01, 0.20, 0., 0.013, x, y + 0.06, z, 0.008]);
            s.paint(Sculpt::GLOSS, red[i]).at(x, y, z).lathe(14, 1., 1., &arr![-0.11, 0., -0.095, 0.055, -0.063, 0.091, 0., 0.113, 0.067, 0.09, 0.098, 0.05,
                0.09, 0.]);
            s.paint(Sculpt::WOOD, 0x52182c).gem(0., 0., 0.101, 0.018).at(0., 0., 0.);
        }
        s.paint(Sculpt::WOOD, 0x68532a).bar(6, &arr![0., 0.14, 0., 0.016, 0.06, 0.28, 0.01, 0.011]);
        for d in arr![-1, 1].iter() {
            let a: Arr<f64> = arr![0., 0.20, 0.];
            let b: Arr<f64> = arr![d as f64 * 0.13, 0.245, -0.02];
            let c: Arr<f64> = arr![d as f64 * 0.25, 0.17, 0.];
            s.paint(Sculpt::SKIN, 0x619533).face(&a, &b, &c, &arr![d as f64 * 0.135, 0.19, 0.091]);
            s.paint(Sculpt::SKIN, 0x407336).face(&a, &arr![d as f64 * 0.14, 0.19, -0.098], &c, &b);
        }
    }
    pub fn heart(s: &Ref<Shape>, shell: i32, light: i32, core: i32) {
        let r: Random = Random::new(shell as i64);
        s.paint(Sculpt::GLOW, light).glow(0.9).gem(-0.08, 0.05, 0., 0.17).gem(0.08, 0.05, 0., 0.17).paint(Sculpt::GLOW, light).glow(0.9).gem(0., -0.10, 0.,
            0.16).paint(Sculpt::GLOW, core).glow(1.).gem(0., 0.02, 0.13, 0.055);
        for i in 0_i32..15 {
            let a: f64 = i as f64 * 2.4;
            let t: f64 = i as f64 / 14.;
            let w: f64 = 0.22 * (PI * min(1., 0.25 + t * 0.75)).sin();
            let x: f64 = a.cos() * w * 1.1;
            let z: f64 = a.sin() * w * 0.85;
            let y: f64 = -0.26 + t * 0.46 + (if x.abs() > 0.10 && t > 0.7 { 0.05 } else { 0. });
            s.paint(Sculpt::GLOSS, if i % 3 == 0 { Gear::light(shell, 1.35) } else { shell }).gem(x, y, z, 0.062 + r.next_double() * 0.03);
        }
    }
    pub fn light(c: i32, k: f64) -> i32 {
        let mut o: i32 = 0;
        for i in (0..24).step_by(8) { o |= (min(255., (c >> i & 255) as f64 * k) as i32) << i; }
        o
    }
    /// One link of a chain.
    pub fn link(&self) -> Ref<Look> {
        if self.link.peek().is_null() {
            let s: Ref<Shape> = Shape::new();
            let q: Arr<f64> = Arr::<f64>::new(9 * 4);
            for i in 0..9 {
                let a: f64 = i as f64 * PI / 4.;
                q.set(i * 4, a.cos() * 0.013);
                q.set(i * 4 + 1, 0.);
                q.set(i * 4 + 2, a.sin() * 0.024);
                q.set(i * 4 + 3, 0.0052);
            }
            s.paint(Sculpt::METAL, 0x8c8f98).bar(5, &q);
            self.link.set(Gear::finish(&s));
        }
        self.link.get()
    }
    /// The ball of a flail, its middle at the origin, the ring for the chain towards +z.
    pub fn ball(&self, t: &Ref<items::Tool>) -> Ref<Look> {
        self.made.compute_if_absent(cat!("ball ", t.key()), |k: &Str| {
            let l: Ref<Look> = Arms::part(t, &s!("flailball"), &Default::default());
            if !l.is_null() { l.aura.set(t.rarity.get().aura()); }
            return l.clone();
        })
    }
    /// A shield, its front towards +x and its top towards +z.
    pub fn shield(&self, w: &Ref<Wear>) -> Ref<Look> {
        self.made.compute_if_absent(w.key(), |k: &Str| {
            let l: Ref<Look> = self.own(&Arms::shield(w), models::How::HELD, &arr![w.name.get(), cat!(w.guard().name, "shield"),
                if Arms::proud(w) { s!("Wardens Buckler") } else { s!("") }]);
            l.aura.set(w.rarity.get().aura());
            return l.clone();
        })
    }
    /// Draws an item around its middle at a world position (camera-relative), turned by q and scaled so its longest side is size.
    pub fn draw(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, size: f64, hurt: f32, light: f32) { self.draw_9(l, x, y, z, q, size, hurt, light,
        0.); }
    /// glow lets the thing shine by itself a little.
    pub fn draw_9(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, size: f64, hurt: f32, light: f32, glow: f32) {
        if l.is_null() { return; }
        let s: f64 = size / l.size.get() as f64;
        {
            let mut i: i32 = 0;
            while i < l.mesh.peek().bones.get() {
                Pose::put(&self.m, i * 12, q, x, y, z, l.cx.get() as f64, l.cy.get() as f64, l.cz.get() as f64, s, s, s);
                i += 1;
            }
        }
        self.R.bodies.draw_15(l.mesh.peek(), &self.m, -1, 0, 0, &Arr::NULL, l.a.get(), l.b.get(), l.c.get(), hurt, 0., glow, light, 0, l.aura.get());
    }
    /// Draws a held weapon with its grip at the given point.
    pub fn hold(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, s: f64, hurt: f32) { self.hold_9(l, x, y, z, q, s, hurt, 0., 0.); }
    /// gone and glow as for Bodies.draw, so that ghosts carry ghostly things.
    pub fn hold_9(&self, l: &Ref<Look>, x: f64, y: f64, z: f64, q: &Arr<f64>, s: f64, hurt: f32, gone: f32, glow: f32) {
        Pose::put(&self.m, 0, q, x, y, z, 0., 0., 0., s, s, s);
        self.R.bodies.draw_15(l.mesh.peek(), &self.m, -1, 0, 0, &Arr::NULL, l.a.get(), l.b.get(), 0, hurt, gone, glow, -1., 0,
            if glow >= 2. { 0 } else { l.aura.get() });
    }
    // Icon cell of an item, rendering it the first time it is needed (outside a frame: call ready() first).
    /// A picture that somebody else paints around the origin at a size of about 1.3; ready says when everything for it exists.
    pub fn picture(&self, key: &Str, ready: &Fun<dyn Fn() -> bool>, draw: &Fun<dyn Fn()>) -> i32 {
        let c: Option<i32> = self.icons.get(key);
        if !c.is_none() { self.seen(c.unwrap_or_else(|| rt::shared::null())) } else { self.take(key, &Job::new(ready, draw, &Ref::NULL)) }
    }
    pub fn icon(&self, s: &Ref<items::Stack>) -> i32 {
        self.icon_2(&(if s.id.get() == Items::PESO { cat!("peso", Peso::step(s.n.get())) } else if !s.tool.peek().is_null() { s.tool.peek().key() } else if !s.wear.peek().is_null() { s.wear.peek().key() } else { cat!("i", s.id.get()) }), s)
    }
    pub fn icon_1(&self, id: i32) -> i32 { self.icon_2(&cat!("i", id), &items::Stack::new_2(id, 1)) }
    /// The picture of an enchantment: a cell of the sheet (0 while it is being read), or -1 when art/enchantments has none.
    pub fn icon_charm(&self, c: Charm) -> i32 {
        let a: Task<Arr<i8>> = Art::charm(c);
        if a.is_null() { return -1; }
        let i: Option<i32> = self.icons.get(&cat!("charm ", c));
        if !i.is_none() { self.seen(i.unwrap_or_else(|| rt::shared::null())) } else {
            self.take(&cat!("charm ", c), &Job::new_4(&{
                let a = a.clone();
                fun!(move || a.is_done())
            }, &Default::default(), &Ref::NULL, &a))
        }
    }
    pub fn icon_2(&self, k: &Str, s: &Ref<items::Stack>) -> i32 {
        let c: Option<i32> = self.icons.get(k);
        if !c.is_none() { return self.seen(c.unwrap_or_else(|| rt::shared::null())); }
        let art: Task<Arr<i8>> = Art::item(s);
        if !art.is_null() {
            self.take(k, &Job::new_4(&{
                let art = art.clone();
                fun!(move || art.is_done())
            }, &Default::default(), s, &art))
        } else {
            self.take(k, &Job::new(&{
                let s = s.clone();
                let this = me(self);
                fun!(move || !this.of(&s).is_null())
            }, &{
                let s = s.clone();
                let this = me(self);
                fun!(move || {
                    this.paint(&s, &(if !s.tool.peek().is_null() && List::of_arr(&Gear::called(s.tool.peek())).any_match(|a0: &Str| Models::has(a0)) { this.tool(&s.tool.get()) } else if !s.tool.peek().is_null() {
                        this.made.compute_if_absent(cat!("picture ", s.tool.peek().key()), |q: &Str| Gear::weapon_2(&s.tool.get(), true))
                    } else if s.id.get() == Items::BOAT {
                        this.made.compute_if_absent(s!("picture boat"), |q: &Str| {
                            let o: Ref<Shape> = Shape::new();
                            Boat::hull(&o);
                            Boat::sail(&o);
                            return Gear::finish(&o.warp(&fun!(move |p: &Arr<f64>| {
                                if p[1] > 0.7 { p.set(1, 0.7 + (p[1] - 0.7) * 0.72); }
                                p.mul(0, 1.25);
                            })));
                        })
                    } else { this.of(&s) }));
                })
            }, s))
        }
    }
    pub fn seen(&self, c: i32) -> i32 {
        self.used.set(c, self.turn.get());
        if self.painted[c] { c } else { 0 }
    }
    pub fn take(&self, key: &Str, j: &Ref<Job>) -> i32 {
        let mut c: i32 = if self.next.get() < Gear::CELLS { self.next.inc() } else { 1 };
        if self.next.get() >= Gear::CELLS && !self.owner[c].is_null() {
            for i in 2..Gear::CELLS {
                if self.used[i] < self.used[c] { c = i; }
            }
            self.icons.remove(&self.owner[c].clone());
            self.queue.remove(&Some(c).unwrap_or_else(|| rt::shared::null()));
        }
        self.owner.set(c, key.clone());
        self.painted.set(c, false);
        self.jobs.set(c, j.clone());
        self.used.set(c, self.turn.get());
        self.icons.put_quiet(key.clone(), c);
        self.queue.add(c);
        0
    }
    /// Is every picture asked for painted?
    pub fn idle(&self) -> bool { self.queue.is_empty() }
    /// What is still to be painted, for tests.
    pub fn waiting(&self) -> Str {
        let s: Text = Text::new();
        for c in self.queue.iter() { s.append(&self.owner[c].clone()).append(&s!("  ")); }
        s.to_str()
    }
    /// Paints pictures that were asked for, for at most so many thousandths of a second (one at least); call once per frame before drawing. Things whose shape
    /// is still being made wait without holding up the others.
    pub fn ready(&self, ms: f64) {
        self.turn.add(1);
        let mut any: bool = false;
        let end: i64 = nano_time() + (ms * 1e6) as i64;
        {
            let mut n: i32 = self.queue.size();
            while n > 0 && (!any || nano_time() < end) {
                'c1: {
                    let c: i32 = self.queue.poll().unwrap_or_else(|| rt::shared::null());
                    let j: Ref<Job> = self.jobs[c].clone();
                    if !(j.ready)() {
                        if self.turn.get() - self.used[c] > 600 {
                            self.icons.remove(&self.owner[c].clone());
                            self.owner.set(c, Str::NULL);
                            self.used.set(c, -1);
                        } else { self.queue.add(c); }
                        break 'c1;
                    }
                    if !j.art.is_null() { self.R.icon_2(c, &j.art.get()); } else { self.R.icon(c, &j.draw); }
                    self.painted.set(c, true);
                    self.jobs.set(c, Ref::NULL);
                    any = true;
                }
                n -= 1;
            }
        }
        if any { self.R.icons_done(); }
    }
    pub fn paint(&self, s: &Ref<items::Stack>, l: &Ref<Look>) { self.paint_3(s, l, &Gear::pose(s, l)); }
    pub fn pose(s: &Ref<items::Stack>, l: &Ref<Look>) -> Arr<f64> {
        if !s.wear.peek().is_null() {
            return match s.wear.peek().slot.get() {
                wear::Slot::CLOAK => { Gear::front(3.75, 0.) }
                wear::Slot::CHEST => { Gear::front(0.42, 0.) }
                wear::Slot::LEGS => { Gear::front(0.85, 0.) }
                wear::Slot::HEAD => { Gear::front(0.35, 0.) }
                wear::Slot::SHIELD => { Gear::st().SHIELD.clone() }
                _ => { Gear::front(-0.35, 0.) }
            };
        }
        if !s.tool.peek().is_null() {
            return if s.tool.peek().type_.get() == items::Type::SHOVEL { Q::mul(&Gear::tilt(), &Q::axis(0., 0., 1., PI / 2.)) } else { Gear::tilt() };
        }
        let id: i32 = s.id.get();
        if Blocks::block(id) && Blocks::st().KIND[id] as i32 != Blocks::K_PLANT as i32 && l.size.get() as f64 > 0.8
            && !Props::is(id) { return if id == Blocks::DOOR { Gear::front(0.30, 0.) } else { Q::id() }; }
        let m: Meat = Meat::of(id);
        if id == Items::MEAT || id == Items::ROAST || !m.is_null() && m.cut.get() == meat::Cut::HAUNCH { return Gear::front(3.14, 0.); }
        if !m.is_null() && (m.cut.get() == meat::Cut::STEAK || m.cut.get() == meat::Cut::CHOP) { return Gear::st().SLICE.clone(); }
        match id {
            Items::BOW => { Gear::front(1.65, 0.1) }
            Items::COPPER_BAR | Items::IRON_BAR | Items::GOLD_BAR | Items::EMBER_BAR | Items::FROST_BAR | Items::MOON_BAR | Items::SKY_BAR | Items::STAR_BAR | Items::WRAITHCLOTH => { Gear::front(0., 0.) }
            Items::HIDE | Items::DRAGONSCALE => { Gear::front(4.71, 0.) }
            Items::STEW | Items::PIE => { Gear::front(1.57, 0.) }
            Items::GLIDER => { Gear::front(1.57, 0.25) }
            Items::FRIED_EGG => { Gear::front(0., 0.45) }
            Items::BOAT => { Gear::front(1.75, 0.05) }
            Blocks::LADDER | Props::BANNER => { Gear::front(0.25, 0.) }
            Props::WEB => { Gear::front(0.36, 0.) }
            Blocks::HEATHER | Blocks::REED => { Gear::front(0.15, 0.18) }
            Props::SIGN => { Gear::front(1.95, 0.) }
            _ => {
                if l.dz.get() > 1.7 * max(l.dx.get(), l.dy.get()) { Gear::tilt() } else if id >= 256 && l.dy.get() < 0.45 * min(l.dx.get(),
                    l.dz.get()) { Gear::front(0.3, 0.40) } else if id >= 256 { Gear::st().THING.clone() } else { Q::axis(0., 1., 0., -0.6) }
            }
        }
    }
    pub fn paint_3(&self, s: &Ref<items::Stack>, l: &Ref<Look>, q: &Arr<f64>) { self.draw(l, 0., 0., 0., q, Gear::fit(l, q, 1.3), 0., 1.); }
    /// Turned towards the viewer of a picture: first about the upright axis (0 shows the front, +z), then the top comes forward.
    pub fn front(yaw: f64, tip: f64) -> Arr<f64> {
        Q::mul(&Q::axis((-0.62_f64).cos(), 0., (-0.62_f64).sin(), tip), &Q::axis(0., 1., 0., yaw))
    }
    // flat cuts show their broad side
    /// Size that makes a look fill the same share of its icon, whatever its shape.
    pub fn fit(l: &Ref<Look>, q: &Arr<f64>, want: f64) -> f64 {
        let cy: f64 = (-0.62_f64).cos();
        let sy: f64 = (-0.62_f64).sin();
        let sp: f64 = (-0.52_f64).sin();
        let cp: f64 = (-0.52_f64).cos();
        let mut rx: f64 = 0.;
        let mut ry: f64 = 0.;
        for i in 0_i32..4 {
            let p: Arr<f64> = Q::rot(q, l.dx.get() / 2. * (if i & 1 == 0 { 1 } else { -1 }) as f64, l.dy.get() / 2. * (if i & 2 == 0 { 1 } else { -1 }) as f64,
                l.dz.get() / 2.);
            rx = max(rx, (p[0] * cy + p[2] * sy).abs());
            ry = max(ry, (-p[0] * sy * sp + p[1] * cp + p[2] * cy * sp).abs());
        }
        want / 2. / max(rx, ry) * l.size.get() as f64
    }
    pub fn tilt() -> Arr<f64> {
        let cy: f64 = (-0.62_f64).cos();
        let sy: f64 = (-0.62_f64).sin();
        let rt: Arr<f64> = arr![cy, 0., sy];
        let cp: Arr<f64> = arr![-sy * (-0.52_f64).sin(), (-0.52_f64).cos(), cy * (-0.52_f64).sin()];
        let dir: Arr<f64> = arr![rt[0] * 0.7 + cp[0] * 0.72, rt[1] * 0.7 + cp[1] * 0.72, rt[2] * 0.7 + cp[2] * 0.72];
        let q: Arr<f64> = Q::between(0., 0., 1., dir[0], dir[1], dir[2]);
        let e: Arr<f64> = Q::rot(&q, 0., -1., 0.);
        let w: Arr<f64> = arr![rt[0] * 0.7 - cp[0] * 0.7, -cp[1] * 0.7, rt[2] * 0.7 - cp[2] * 0.7];
        Q::mul(&Q::between(e[0], e[1], e[2], w[0], w[1], w[2]), &q)
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Look {
    pub model_name: Var<Str>,
    pub dx: Var<f64>,
    pub dy: Var<f64>,
    pub dz: Var<f64>,
    pub mesh: Var<Ref<bodies::Mesh>>,
    /// Simpler, for the distance; only models of somebody else have it.
    pub far: Var<Ref<bodies::Mesh>>,
    pub cx: Var<f32>,
    pub cy: Var<f32>,
    pub cz: Var<f32>,
    pub size: Var<f32>,
    /// Second hand's copy for paired weapons.
    pub pair: Var<bool>,
    pub muzzle_y: Var<f64>,
    pub muzzle_z: Var<f64>,
    /// It is a model from art/models.
    pub own: Var<bool>,
    /// Where the chain of a flail hangs.
    pub ring_z: Var<f64>,
    /// Colours of clothing.
    pub a: Var<i32>,
    pub b: Var<i32>,
    pub c: Var<i32>,
    /// Light of its rarity, see Bodies.aura.
    pub aura: Var<i32>,
    pub radius: Var<f64>,
}
impl rt::Obj for Look {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 233, name: "hp.Gear$Look", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.mesh, to);
        rt::cycles::see(&self.far, to);
    }
}
#[allow(dead_code)]
impl Look {
    pub fn new() -> Ref<Look> {
        let it = Ref::<Look>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.a.set(0xffffff);
        self.b.set(0xffffff);
        self.radius.set(Pose::THIN);
    }
    pub fn thick(&self) -> f64 { self.radius.get() }
}

// The sheet of pictures has 1024 cells. Cell 0 stays empty and stands for a picture that is still to be painted; when all others are in use, the one nobody
// has looked at for the longest time makes room.
#[derive(Default)]
#[repr(C)]
pub struct Job {
    pub ready: Fun<dyn Fn() -> bool>,
    pub draw: Fun<dyn Fn()>,
    pub what: Ref<items::Stack>,
    pub art: Task<Arr<i8>>,
}
impl rt::Obj for Job {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 234, name: "hp.Gear$Job", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.what, to);
        rt::cycles::see(&self.art, to);
    }
}
#[allow(dead_code)]
impl Job {
    pub fn new_4(ready: &Fun<dyn Fn() -> bool>, draw: &Fun<dyn Fn()>, what: &Ref<items::Stack>, art: &Task<Arr<i8>>) -> Ref<Job> {
        Ref::new(Job { ready: ready.clone(), draw: draw.clone(), what: what.clone(), art: art.clone() })
    }
    pub fn new(r: &Fun<dyn Fn() -> bool>, d: &Fun<dyn Fn()>, w: &Ref<items::Stack>) -> Ref<Job> { Self::new_4(r, d, w, &Task::NULL) }
}

